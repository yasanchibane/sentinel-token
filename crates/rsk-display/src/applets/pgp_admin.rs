// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Local OpenPGP setup while the card worker is parked.
#[cfg(test)]
#[path = "pgp_admin_tests.rs"]
mod admin_tests;

use super::*;
use rsk_openpgp::{
    consts::*,
    panel::{self, Action, Algorithm, Role, Touch},
};
use rsk_sdk::{PinEntry, Presence, Sw, UserPresence};

struct Code {
    bytes: Secret<[u8; PIN_MAX_LEN]>,
    len: usize,
}

impl Code {
    fn digits(&self) -> &[u8] {
        &self.bytes.expose()[..self.len]
    }
}

#[derive(Clone, Copy)]
enum Reference {
    User,
    Admin,
    Reset,
}
impl Reference {
    fn minimum(self) -> usize {
        match self {
            Self::User => PW1_MIN_LEN,
            _ => PW3_MIN_LEN,
        }
    }
    fn title(self) -> &'static str {
        match self {
            Self::User => "OpenPGP user PIN",
            Self::Admin => "OpenPGP admin PIN",
            Self::Reset => "Reset code",
        }
    }
}

fn name(role: Role) -> &'static str {
    match role {
        Role::Sign => "Signature",
        Role::Decrypt => "Encryption",
        Role::Authenticate => "Authentication",
    }
}
fn policy(touch: Touch) -> &'static str {
    match touch {
        Touch::Off => "Touch off",
        Touch::On => "Touch required",
        Touch::Permanent => "Permanent until reset",
    }
}

fn timestamp(date: &[u8]) -> Option<u32> {
    if date.len() != 8 || !date.iter().all(u8::is_ascii_digit) {
        return None;
    }
    let number = |bytes: &[u8]| {
        bytes
            .iter()
            .fold(0u32, |n, b| n * 10 + u32::from(*b - b'0'))
    };
    let year = number(&date[..4]);
    let month = number(&date[4..6]);
    let day = number(&date[6..]);
    if !(1970..=2106).contains(&year) || !(1..=12).contains(&month) {
        return None;
    }
    let leap = |y: u32| y.is_multiple_of(4) && (!y.is_multiple_of(100) || y.is_multiple_of(400));
    let months = [
        31,
        if leap(year) { 29 } else { 28 },
        31,
        30,
        31,
        30,
        31,
        31,
        30,
        31,
        30,
        31,
    ];
    let index = month as usize - 1;
    if day == 0 || day > months[index] {
        return None;
    }
    let days = (1970..year).map(|y| 365 + u32::from(leap(y))).sum::<u32>()
        + months[..index].iter().sum::<u32>()
        + day
        - 1;
    days.checked_mul(86400).filter(|v| *v != 0)
}

struct Bindings<F>(F);
impl<F: FnMut() -> bool> UserPresence for Bindings<F> {
    fn request(&mut self, _: Confirm<'_>) -> Presence {
        if (self.0)() {
            Presence::Confirmed
        } else {
            Presence::Declined
        }
    }
}

impl<'a, P, T, H, S, R> Local<'_, 'a, P, T, H, S, R>
where
    P: rsk_ui::scene::FrameTarget,
    T: TouchPad,
    H: Hooks,
    S: rsk_fs::Storage,
    R: rsk_sdk::Rng,
{
    fn pgp_prepare(&mut self) -> bool {
        if !self.local_pin_gate(PinScope::Device) {
            return false;
        }
        let mkek = read_fused(self.cells.keys.mkek_source);
        let Some(dev) = self.cells.keys.device(&mkek) else {
            return false;
        };
        let result = panel::prepare(
            &dev,
            &mut self.cells.fs.borrow_mut(),
            &mut *self.cells.rng.borrow_mut(),
        );
        match result {
            Ok(()) => true,
            Err(Sw::CONDITIONS_NOT_SATISFIED) => {
                self.key_note(
                    "Setup unavailable",
                    &["Check card state and", "host PIN derivation"],
                );
                false
            }
            Err(_) => {
                self.key_note("Card unavailable", &["Check storage and", "OpenPGP status"]);
                false
            }
        }
    }

    fn pgp_entry(
        &mut self,
        title: &'static str,
        min: usize,
        caption: Option<PinCaption>,
    ) -> Option<Code> {
        let mut bytes = Secret::<[u8; PIN_MAX_LEN]>::zeroed();
        let PinEntry::Entered(len) =
            self.collect_pin(title, caption, min, min as u8, bytes.expose_mut(), true)
        else {
            return None;
        };
        Some(Code { bytes, len })
    }

    fn pgp_code(&mut self, which: Reference) -> Option<Code> {
        let info = rsk_openpgp::info::read_info(&mut self.cells.fs.borrow_mut());
        let left = match which {
            Reference::Admin => Some(info.pw3_retries),
            Reference::User => Some(info.pw1_retries),
            Reference::Reset => None,
        };
        if left == Some(0) {
            match which {
                Reference::User => self.key_note(
                    "User PIN blocked",
                    &[
                        "Use the admin PIN or",
                        "your reset code in",
                        "PINs & recovery",
                    ],
                ),
                Reference::Admin => self.key_note(
                    "Admin PIN blocked",
                    &["Card reset clears keys", "Check your backups"],
                ),
                Reference::Reset => return None,
            }
            return None;
        }
        self.pgp_entry(
            which.title(),
            which.minimum(),
            left.map(|left| PinCaption::TriesRemaining { left }),
        )
    }

    fn pgp_new(&mut self, which: Reference) -> Option<Code> {
        let title = match which {
            Reference::User => "New user PIN",
            Reference::Admin => "New admin PIN",
            Reference::Reset => "New reset code",
        };
        let first = self.pgp_entry(title, which.minimum(), Some(PinCaption::ChoosePin))?;
        let second = self.pgp_entry(title, which.minimum(), Some(PinCaption::Reenter))?;
        if !rsk_crypto::ct_eq(first.digits(), second.digits()) {
            self.key_note("Codes differ", &["Nothing changed"]);
            return None;
        }
        Some(first)
    }

    fn pgp_result(&mut self, result: Result<(), Sw>) -> bool {
        self.hooks.note_local_card_changed();
        match result {
            Ok(()) => {
                self.show_success(SuccessKind::Approved, Some(SUCCESS_POP_MS));
                return true;
            }
            Err(Sw::PIN_BLOCKED) => self.key_note(
                "OpenPGP blocked",
                &["Check retries in OpenPGP", "and PINs & recovery"],
            ),
            Err(sw) if sw.sw1() == 0x63 || sw == Sw::SECURITY_STATUS_NOT_SATISFIED => {
                self.key_note("Check PIN or code", &["Check remaining tries"])
            }
            Err(Sw::CONDITIONS_NOT_SATISFIED) => self.key_note(
                "Check card setup",
                &["Check occupied slots,", "certificates and touch"],
            ),
            Err(Sw::WRONG_LENGTH) => self.key_note(
                "Size not supported",
                &["Check code length or", "certificate size"],
            ),
            Err(Sw::SECURE_MESSAGE_EXEC_ERROR) => {
                self.key_note("Signing cancelled", &["No certificate saved"])
            }
            Err(_) => self.key_note(
                "Check card state",
                &["Review each slot before", "trying again"],
            ),
        }
        false
    }

    fn pgp_apply(&mut self, code: Code, action: Action<'_>) -> bool {
        let mkek = read_fused(self.cells.keys.mkek_source);
        let Some(dev) = self.cells.keys.device(&mkek) else {
            return false;
        };
        let result = panel::apply(
            &dev,
            &mut self.cells.fs.borrow_mut(),
            &mut *self.cells.rng.borrow_mut(),
            code.digits(),
            action,
        );
        self.pgp_result(result)
    }

    fn pgp_pins(&mut self) {
        let Some(i) = self.key_menu(
            "PINs & recovery",
            &[
                ("Change user PIN", ""),
                ("Change admin PIN", ""),
                ("Set reset code", ""),
                ("Clear reset code", ""),
                ("Unblock with admin", ""),
                ("Use reset code", ""),
            ],
        ) else {
            return;
        };
        if !self.pgp_prepare() {
            return;
        }
        let Some(code) = self.pgp_code(match i {
            0 => Reference::User,
            5 => Reference::Reset,
            _ => Reference::Admin,
        }) else {
            return;
        };
        if i == 3 {
            if self.key_hold(
                "Clear reset code?",
                &["Admin PIN can still", "unblock the user PIN"],
                true,
            ) {
                self.pgp_apply(code, Action::ResetCode(&[]));
            }
            return;
        }
        let Some(new) = self.pgp_new(match i {
            1 => Reference::Admin,
            2 => Reference::Reset,
            _ => Reference::User,
        }) else {
            return;
        };
        let next = new.digits();
        let action = match i {
            0 => Action::ChangeUser(next),
            1 => Action::ChangeAdmin(next),
            2 => Action::ResetCode(next),
            4 => Action::Unblock(next),
            _ => Action::Recover(next),
        };
        self.pgp_apply(code, action);
    }

    fn pgp_touch(&mut self) -> Option<Touch> {
        match self.key_menu(
            "Touch policy",
            &[("Required", ""), ("Off", ""), ("Permanent", "")],
        )? {
            0 => Some(Touch::On),
            1 => Some(Touch::Off),
            _ => Some(Touch::Permanent),
        }
    }

    fn pgp_generate(&mut self, role: Option<Role>) -> Option<()> {
        let title = role.map_or("Three new keys", name);
        let choices = if role.is_some() { 4 } else { 3 };
        let curve = match role {
            Some(Role::Decrypt) => "Curve25519",
            Some(_) => "Ed25519",
            None => "Ed25519 + CV25519",
        };
        let (algo, label) = match self.key_menu(
            title,
            &[(curve, ""), ("P-256", ""), ("P-384", ""), ("RSA", "")][..choices],
        )? {
            0 => (Algorithm::Curve25519, curve),
            1 => (Algorithm::P256, "P-256"),
            2 => (Algorithm::P384, "P-384"),
            _ => match self.key_menu(
                "RSA",
                &[("RSA 2048", ""), ("RSA 3072", ""), ("RSA 4096", "")],
            )? {
                0 => (Algorithm::Rsa2048, "RSA 2048"),
                1 => (Algorithm::Rsa3072, "RSA 3072"),
                _ => (Algorithm::Rsa4096, "RSA 4096"),
            },
        };
        let touch = self.pgp_touch()?;
        let mut date = [0; 8];
        let PinEntry::Entered(8) = self.collect_pin(
            "Creation date",
            Some(PinCaption::CreationDate),
            8,
            8,
            &mut date,
            true,
        ) else {
            return None;
        };
        let Some(time) = timestamp(&date) else {
            self.key_note("Check date", &["Use YYYYMMDD"]);
            return None;
        };
        let date = core::str::from_utf8(&date).ok()?;
        if !self.pgp_prepare() {
            return None;
        }
        let admin = self.pgp_code(Reference::Admin)?;
        if !self.key_hold(
            "Generate keys?",
            &[
                title,
                label,
                policy(touch),
                date,
                if role.is_none() {
                    "Empty slots only"
                } else {
                    "Keep a public copy"
                },
            ],
            false,
        ) {
            return None;
        }
        let action = if let Some(role) = role {
            let key = if let Some(bits) = algo.rsa_bits() {
                let mkek = read_fused(self.cells.keys.mkek_source);
                let dev = self.cells.keys.device(&mkek)?;
                let checked = panel::verify_admin(
                    &dev,
                    &mut self.cells.fs.borrow_mut(),
                    &mut *self.cells.rng.borrow_mut(),
                    admin.digits(),
                );
                if checked.is_err() {
                    self.pgp_result(checked);
                    return None;
                }
                match self.piv_search_rsa(bits) {
                    Some(k) => Some(k),
                    None => {
                        self.key_note("Generation failed", &[]);
                        return None;
                    }
                }
            } else {
                None
            };
            self.pgp_apply(
                admin,
                Action::Generate {
                    role,
                    algo,
                    time,
                    touch,
                    rsa: key.as_deref(),
                },
            )
        } else {
            let _ = rsk_ui::render_key_note(
                &mut self.frame(),
                "Generating keys",
                &["Keep power connected"],
            );
            self.pgp_apply(admin, Action::Set { algo, time, touch })
        };
        if action
            && role.is_none()
            && self.key_menu(
                "Keys ready",
                &[("Create certificate", ""), ("Finish later", "")],
            )? == 0
        {
            self.pgp_certificate()?
        }
        Some(())
    }

    #[inline(never)]
    fn pgp_certificate(&mut self) -> Option<()> {
        if !self.pgp_prepare() {
            return None;
        }
        let uid = self.collect_label(&self.load_openpgp_cardholder().name, true)?;
        if uid.as_str().trim().is_empty() {
            self.key_note("User ID required", &["Enter a public name"]);
            return None;
        }
        let admin = self.pgp_code(Reference::Admin)?;
        let user = self.pgp_code(Reference::User)?;
        if !self.key_hold(
            "Issue certificate?",
            &[
                uid.as_str(),
                "Sign the public ID",
                "and both subkeys",
                "3 signatures in total",
                "Save to 7F21 / 1",
            ],
            false,
        ) {
            return None;
        }
        let cells = self.cells;
        let mkek = read_fused(cells.keys.mkek_source);
        let dev = cells.keys.device(&mkek)?;
        let mut roles = ["Public user ID", "Encryption key", "Authentication key"].into_iter();
        let mut touch = Bindings(|| {
            roles
                .next()
                .is_some_and(|label| self.key_hold("Sign binding?", &[label, uid.as_str()], false))
        });
        let result = panel::certificate(
            &dev,
            &mut cells.fs.borrow_mut(),
            &mut *cells.rng.borrow_mut(),
            admin.digits(),
            user.digits(),
            uid.as_str().as_bytes(),
            &mut touch,
        );
        self.pgp_result(result);
        Some(())
    }

    fn pgp_change(&mut self, action: Action<'_>, title: &str, lines: &[&str], destructive: bool) {
        if !self.pgp_prepare() {
            return;
        }
        let Some(admin) = self.pgp_code(Reference::Admin) else {
            return;
        };
        if self.key_hold(title, lines, destructive) {
            self.pgp_apply(admin, action);
        }
    }

    #[inline(never)]
    fn pgp_export(&mut self, role: Option<Role>) {
        let mut buf = [0; panel::CERT_MAX];
        let n = if let Some(role) = role {
            panel::public_key(&mut self.cells.fs.borrow_mut(), role, &mut buf).ok()
        } else {
            self.cells.fs.borrow_mut().read(EF_CH_1, &mut buf)
        };
        if let Some(data) = n.and_then(|n| buf.get(..n)).filter(|d| !d.is_empty()) {
            let (title, format) = if role.is_some() {
                ("Public key body", public_qr::Format::Body)
            } else {
                ("Certificate 7F21", public_qr::Format::OpenPgp)
            };
            match self.key_menu(title, &[("Export", "QR"), ("View bytes", "Hex")]) {
                Some(0) => self.public_qr(format, data),
                Some(1) => self.key_bytes(title, data),
                _ => (),
            }
        } else {
            self.key_note("No public data", &["Check slot and date"])
        }
    }

    fn pgp_identity(&mut self) {
        let Some(field) = self.key_menu(
            "Card holder",
            &[("Name", ""), ("Login", ""), ("Language", "")],
        ) else {
            return;
        };
        let Some(value) = self.collect_label(&Label::default(), true) else {
            return;
        };
        let text = value.as_str();
        let (title, action) = match field {
            0 => ("Set public name?", Action::Name(text.as_bytes())),
            1 => ("Set public login?", Action::Login(text.as_bytes())),
            _ => ("Set language?", Action::Language(text.as_bytes())),
        };
        if text.is_empty() {
            return;
        }
        self.pgp_change(action, title, &[text, "Visible to USB clients"], false);
    }

    pub(super) fn pgp_setup(&mut self) {
        match self.key_menu(
            "Card setup",
            &[
                ("Create all keys", ""),
                ("PINs & recovery", ""),
                ("Issue certificate", ""),
                ("View certificate", ""),
                ("Erase certificate", ""),
                ("Card holder", ""),
            ],
        ) {
            Some(0) => {
                self.pgp_generate(None);
            }
            Some(1) => self.pgp_pins(),
            Some(2) => {
                self.pgp_certificate();
            }
            Some(3) => self.pgp_export(None),
            Some(5) => self.pgp_identity(),
            Some(4) => self.pgp_change(
                Action::DeleteCertificate,
                "Erase certificate?",
                &["Cardholder DO 7F21 / 1", "Keeps all private keys"],
                true,
            ),
            _ => (),
        }
    }

    pub(super) fn pgp_slot(&mut self, role: Role, present: bool) {
        let first = if present {
            "Public key"
        } else {
            "Generate key"
        };
        match self.key_menu(
            name(role),
            &[(first, ""), ("Touch policy", ""), ("Erase slot", "")],
        ) {
            Some(0) if present => self.pgp_export(Some(role)),
            Some(0) => {
                self.pgp_generate(Some(role));
            }
            Some(1) => {
                if let Some(touch) = self.pgp_touch() {
                    self.pgp_change(
                        Action::Touch(role, touch),
                        "Change touch?",
                        &[name(role), policy(touch)],
                        false,
                    )
                }
            }
            Some(2) => self.pgp_change(
                Action::Delete(role),
                "Erase slot?",
                &[name(role), "Private key and metadata", "Cannot be undone"],
                true,
            ),
            _ => (),
        }
    }
}
