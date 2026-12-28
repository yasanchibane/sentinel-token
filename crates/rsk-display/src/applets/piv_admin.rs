// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use rsk_piv::{
    files::*,
    info,
    panel::{self, Action},
};
use rsk_sdk::Sw;

#[derive(Clone, Copy)]
enum Edit {
    Key {
        algo: u8,
        pin: u8,
        touch: u8,
        replace: bool,
    },
    Sign,
    RemoveKey,
    RemoveCertificate,
}

impl<'a, P, T, H, S, R> Local<'_, 'a, P, T, H, S, R>
where
    P: rsk_ui::scene::FrameTarget,
    T: TouchPad,
    H: Hooks,
    S: rsk_fs::Storage,
    R: rsk_sdk::Rng,
{
    pub(super) fn choose_retired(&mut self) {
        const NAMES: [&str; 20] = [
            "82", "83", "84", "85", "86", "87", "88", "89", "8A", "8B", "8C", "8D", "8E", "8F",
            "90", "91", "92", "93", "94", "95",
        ];
        let Some(group) = self.key_menu(
            "Retired slots",
            &[
                ("82 - 86", ""),
                ("87 - 8B", ""),
                ("8C - 90", ""),
                ("91 - 95", ""),
            ],
        ) else {
            return;
        };
        let offset = group as usize * 5;
        let mut rows = [("", ""); 5];
        for (i, row) in rows.iter_mut().enumerate() {
            let s = info::read_slot(
                &mut self.cells.fs.borrow_mut(),
                SLOT_RETIRED_FIRST + (offset + i) as u8,
            );
            *row = (
                NAMES[offset + i],
                if s.present {
                    info::algo_name(s.algo)
                } else if s.cert {
                    "Cert"
                } else {
                    "Empty"
                },
            );
        }
        if let Some(i) = self.key_menu("Choose slot", &rows) {
            self.run_piv_slot(SLOT_RETIRED_FIRST + (offset + i as usize) as u8);
        }
    }

    fn piv_options(&mut self, slot: u8, replace: bool) -> Option<Edit> {
        let algo = self.piv_pick_algo(slot)?;
        let pin = match self.key_menu(
            "PIN policy",
            &[
                (
                    "Slot default",
                    info::pin_policy_name(panel::default_pin_policy(slot)),
                ),
                ("Always", ""),
                ("Once", ""),
                ("Never", ""),
            ],
        )? {
            0 => panel::default_pin_policy(slot),
            1 => PINPOLICY_ALWAYS,
            2 => PINPOLICY_ONCE,
            _ => PINPOLICY_NEVER,
        };
        let touch = match self.key_menu(
            "Touch policy",
            &[("Always", ""), ("Cached", ""), ("Never", "")],
        )? {
            0 => TOUCHPOLICY_ALWAYS,
            1 => TOUCHPOLICY_CACHED,
            _ => TOUCHPOLICY_NEVER,
        };
        Some(Edit::Key {
            algo,
            pin,
            touch,
            replace,
        })
    }

    #[inline(never)]
    fn inspect_public(&mut self, slot: u8) {
        let mut buf = [0; rsk_piv::MAX_OBJECT];
        let mkek = read_fused(self.cells.keys.mkek_source);
        let Some(dev) = self.cells.keys.device(&mkek) else {
            return;
        };
        let Ok(n) = panel::public_key(&dev, &mut self.cells.fs.borrow_mut(), slot, &mut buf) else {
            self.key_note("Cannot read key", &["Check slot metadata"]);
            return;
        };
        let key = &buf[..n];
        match self.key_menu(
            "Public key",
            &[
                ("Fingerprint", "SHA-256"),
                ("View DER", "Hex"),
                ("Export", "QR"),
            ],
        ) {
            Some(0) => self.key_bytes("SPKI SHA-256", &rsk_crypto::sha256(key)),
            Some(1) => self.key_bytes("Public key", key),
            Some(2) => self.public_qr(public_qr::Format::PublicKey, key),
            _ => {}
        }
    }

    #[inline(never)]
    fn inspect_cert(&mut self, slot: u8) {
        let mut object = [0; rsk_piv::MAX_OBJECT];
        let Ok(cert) = panel::certificate(&mut self.cells.fs.borrow_mut(), slot, &mut object)
        else {
            self.key_note(
                "Cannot read cert",
                &["Check the PIV object", "or compression."],
            );
            return;
        };
        match self.key_menu(
            "Certificate",
            &[
                ("Fingerprint", "SHA-256"),
                ("View DER", "Hex"),
                ("Export", "QR"),
            ],
        ) {
            Some(0) => self.key_bytes("Cert SHA-256", &rsk_crypto::sha256(cert)),
            Some(1) => self.key_bytes("Certificate", cert),
            Some(2) => self.public_qr(public_qr::Format::X509, cert),
            _ => {}
        }
    }

    fn piv_edit(&mut self, slot: u8, s: info::PivSlot) -> Option<Edit> {
        if s.cert {
            let rows = [
                ("View certificate", ""),
                ("Delete certificate", ""),
                ("Public key", ""),
            ];
            match self.key_menu("PIV certificate", &rows[..if s.present { 3 } else { 2 }])? {
                0 => {
                    self.inspect_cert(slot);
                    None
                }
                1 => Some(Edit::RemoveCertificate),
                _ => {
                    self.inspect_public(slot);
                    None
                }
            }
        } else if s.present {
            let rows = [
                ("Replace key", ""),
                ("Delete key", ""),
                ("Public key", ""),
                ("Self-sign certificate", ""),
            ];
            let count = if matches!(
                s.algo,
                ALGO_ECCP256
                    | ALGO_ECCP384
                    | ALGO_ED25519
                    | ALGO_RSA2048
                    | ALGO_RSA3072
                    | ALGO_RSA4096
            ) {
                4
            } else {
                3
            };
            match self.key_menu("Manage slot", &rows[..count])? {
                0 => self.piv_options(slot, true),
                1 => Some(Edit::RemoveKey),
                2 => {
                    self.inspect_public(slot);
                    None
                }
                _ => Some(Edit::Sign),
            }
        } else {
            self.piv_options(slot, false)
        }
    }

    #[inline(never)]
    pub(super) fn manage_piv(&mut self, slot: u8) {
        let s = info::read_slot(&mut self.cells.fs.borrow_mut(), slot);
        let Some(edit) = self.piv_edit(slot, s) else {
            return;
        };
        if panel::protected(&mut self.cells.fs.borrow_mut()) != Ok(true) {
            if self.key_menu(
                "PIV setup needed",
                &[("Protect mgmt key", ""), ("Cancel", "")],
            ) != Some(0)
            {
                return;
            }
            self.run_protect_mgm_key();
            if self.asleep || panel::protected(&mut self.cells.fs.borrow_mut()) != Ok(true) {
                return;
            }
        }
        if !self.local_pin_gate(PinScope::Device) {
            return;
        }
        let mut buf = Secret::<[u8; PIN_WIRE_LEN]>::zeroed();
        let Some(mut pad) = self.gate_piv_ref(rsk_piv::PinRef::Pin, buf.expose_mut()) else {
            return;
        };
        buf.wipe();
        let mut id = *b"PIV 00";
        const HEX: &[u8] = b"0123456789ABCDEF";
        id[4] = HEX[(slot >> 4) as usize];
        id[5] = HEX[(slot & 15) as usize];
        let name = core::str::from_utf8(&id).unwrap_or("PIV");
        let confirmed = match edit {
            Edit::Key {
                algo,
                pin,
                touch,
                replace,
            } => self.key_hold(
                if replace {
                    "Replace key?"
                } else {
                    "Generate key?"
                },
                &[
                    name,
                    info::algo_name(algo),
                    match pin {
                        PINPOLICY_ONCE => "PIN once",
                        PINPOLICY_ALWAYS => "PIN always",
                        _ => "No PIN",
                    },
                    match touch {
                        TOUCHPOLICY_ALWAYS => "Touch always",
                        TOUCHPOLICY_CACHED => "Touch cached",
                        _ => "No touch",
                    },
                    if replace {
                        "Old key will be lost"
                    } else {
                        "Empty slot"
                    },
                ],
                replace,
            ),
            Edit::Sign => self.key_hold(
                "Self-sign?",
                &[name, info::algo_name(s.algo), "Create a local certificate"],
                false,
            ),
            Edit::RemoveKey => self.key_hold(
                "Delete key?",
                &[name, info::algo_name(s.algo), "Cannot be undone"],
                true,
            ),
            Edit::RemoveCertificate => self.key_hold(
                "Delete certificate?",
                &[name, "Keeps any private key"],
                true,
            ),
        };
        if !confirmed {
            return;
        }
        let rsa = if let Edit::Key { algo, .. } = edit {
            match panel::rsa_bits(algo) {
                Some(bits) => {
                    let Some(key) = self.piv_search_rsa(bits) else {
                        self.key_note("Generation failed", &[]);
                        return;
                    };
                    Some(key)
                }
                _ => None,
            }
        } else {
            None
        };
        let action = match edit {
            Edit::Key {
                algo,
                pin,
                touch,
                replace,
            } => Action::Generate {
                algo,
                pin,
                touch,
                replace,
                rsa: rsa.as_deref(),
            },
            Edit::Sign => Action::SelfSign,
            Edit::RemoveKey => Action::Delete,
            Edit::RemoveCertificate => Action::DeleteCertificate,
        };
        let mkek = read_fused(self.cells.keys.mkek_source);
        let Some(dev) = self.cells.keys.device(&mkek) else {
            return;
        };
        let result = panel::apply(
            &dev,
            &mut self.cells.fs.borrow_mut(),
            &mut *self.cells.rng.borrow_mut(),
            slot,
            pad.expose(),
            action,
        );
        pad.wipe();
        self.piv_result(result);
    }

    fn piv_result(&mut self, result: Result<(), Sw>) {
        self.hooks.note_local_card_changed();
        match result {
            Ok(()) => self.show_success(SuccessKind::Approved, Some(SUCCESS_POP_MS)),
            Err(Sw::PIN_BLOCKED) => self.key_note(
                "PIV PIN blocked",
                &["Use your PUK in", "Security / PIV PIN"],
            ),
            Err(sw) if sw.sw1() == 0x63 => {
                self.key_note("Wrong PIV PIN", &["Check remaining tries"])
            }
            Err(_) => self.key_note("PIV change failed", &["Check the slot and PIN"]),
        }
    }
}

#[cfg(test)]
#[path = "piv_admin_tests.rs"]
mod admin_tests;
