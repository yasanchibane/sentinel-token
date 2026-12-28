// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

#![allow(clippy::unwrap_used, reason = "fixed test fixtures")]
use super::*;
use rsk_fs::storage::ram::RamStorage;
struct Rand(u8);
impl Rng for Rand {
    fn fill(&mut self, out: &mut [u8]) {
        self.0 = self.0.wrapping_add(1);
        out.fill(self.0);
    }
}
fn generate(algo: u8, replace: bool) -> Action<'static> {
    Action::Generate {
        algo,
        pin: PINPOLICY_ALWAYS,
        touch: TOUCHPOLICY_CACHED,
        replace,
        rsa: None,
    }
}
#[test]
fn local_slot_edits_need_escrow_pin_and_explicit_replacement() {
    struct Serial(u8);
    impl Rng for Serial {
        fn fill(&mut self, out: &mut [u8]) {
            out.fill(self.0);
        }
    }
    let mut fs = Fs::new(RamStorage::new());
    let dev = Device {
        serial_hash: &[1; 32],
        serial_id: &[2; 8],
        otp_key: None,
        latched: false,
    };
    let mut rng = Rand(0);
    scan_files(&dev, &mut fs, &mut rng).unwrap();
    let slot = SLOT_SIGNATURE;
    assert!(can_enroll(&dev, &mut fs).unwrap());
    assert!(
        apply(
            &dev,
            &mut fs,
            &mut rng,
            slot,
            &DEFAULT_PIN,
            generate(ALGO_ECCP256, false)
        )
        .is_err()
    );
    assert_eq!(protect_mgm_key(&dev, &mut fs, &mut rng), Sw::OK);
    for forbidden in [SLOT_CARDMGM, SLOT_ATTESTATION, 0x81, 0x96] {
        assert!(
            apply(
                &dev,
                &mut fs,
                &mut rng,
                forbidden,
                &DEFAULT_PIN,
                generate(ALGO_ECCP256, false)
            )
            .is_err()
        );
    }
    assert!(
        apply(
            &dev,
            &mut fs,
            &mut rng,
            slot,
            b"99999999",
            generate(ALGO_ECCP256, false)
        )
        .is_err()
    );
    assert_eq!(reference_retries_left(&mut fs, PinRef::Pin), Some(2));
    for (slot, algo) in [
        (slot, ALGO_ECCP256),
        (SLOT_AUTHENTICATION, ALGO_ED25519),
        (SLOT_RETIRED_LAST, ALGO_ECCP384),
        (SLOT_CARDAUTH, ALGO_X25519),
    ] {
        apply(
            &dev,
            &mut fs,
            &mut rng,
            slot,
            &DEFAULT_PIN,
            generate(algo, false),
        )
        .unwrap();
        let s = info::read_slot(&mut fs, slot);
        assert_eq!(
            (s.algo, s.pin_policy, s.touch_policy),
            (algo, PINPOLICY_ALWAYS, TOUCHPOLICY_CACHED)
        );
        assert!(
            apply(
                &dev,
                &mut fs,
                &mut rng,
                slot,
                &DEFAULT_PIN,
                generate(algo, false)
            )
            .is_err()
        );
        let mut spki = [0; MAX_OBJECT];
        let n = public_key(&dev, &mut fs, slot, &mut spki).unwrap();
        assert!(n > 32);
        // Exercise both setting the positive serial prefix and retaining an existing one.
        let seed = if algo == ALGO_ED25519 { 0xff } else { 0x05 };
        let result = apply(
            &dev,
            &mut fs,
            &mut Serial(seed),
            slot,
            &DEFAULT_PIN,
            Action::SelfSign,
        );
        if algo == ALGO_X25519 {
            assert!(result.is_err());
            continue;
        }
        result.unwrap();
        let mut buf = [0; MAX_OBJECT];
        let der = certificate(&mut fs, slot, &mut buf).unwrap();
        let (rest, cert) = x509_parser::parse_x509_certificate(der).unwrap();
        assert!(rest.is_empty());
        let mut serial = [seed; 20];
        serial[0] = if seed == 0xff { 0x7f } else { 0x45 };
        assert_eq!(cert.raw_serial(), serial);
        assert_eq!(cert.public_key().raw, spki.get(..n).unwrap());
        assert_eq!(cert.issuer(), cert.subject());
        assert!(!cert.is_ca());
        assert!(
            apply(
                &dev,
                &mut fs,
                &mut rng,
                slot,
                &DEFAULT_PIN,
                generate(algo, true)
            )
            .is_err()
        );
        assert!(apply(&dev, &mut fs, &mut rng, slot, &DEFAULT_PIN, Action::Delete).is_err());
        apply(
            &dev,
            &mut fs,
            &mut rng,
            slot,
            &DEFAULT_PIN,
            Action::DeleteCertificate,
        )
        .unwrap();
        apply(
            &dev,
            &mut fs,
            &mut rng,
            slot,
            &DEFAULT_PIN,
            generate(ALGO_ECCP256, true),
        )
        .unwrap();
        apply(&dev, &mut fs, &mut rng, slot, &DEFAULT_PIN, Action::Delete).unwrap();
        assert!(!info::read_slot(&mut fs, slot).present);
    }
}
