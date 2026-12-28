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
fn device() -> Device<'static> {
    Device {
        serial_hash: &[1; 32],
        serial_id: &[2; 8],
        otp_key: None,
        latched: false,
    }
}

#[test]
fn panel_offers_only_supported_rsa_sizes() {
    for algo in 0..=u8::MAX {
        let bits = match algo {
            ALGO_RSA2048 => Some(2048),
            ALGO_RSA3072 => Some(3072),
            ALGO_RSA4096 => Some(4096),
            _ => None,
        };
        assert_eq!(rsa_bits(algo), bits, "algorithm {algo:#x}");
    }
}

#[test]
fn certificate_buffer_fits_the_largest_wrapped_leaf_exactly() {
    let leaf = [0xa5; rsk_x509::MAX_CERT];
    let mut object = [0; MAX_OBJECT];
    let n = wrap_cert_object(&leaf, &mut object);
    assert_eq!(n, CERT_OBJECT_CAPACITY);
    assert_eq!(
        find_tag(object.get(..n).unwrap(), 0x70),
        Some(leaf.as_slice())
    );
}

#[test]
fn a_custom_management_key_requires_existing_escrow() {
    let dev = device();
    let mut fs = Fs::new(RamStorage::new());
    let mut rng = Rand(0);
    scan_files(&dev, &mut fs, &mut rng).unwrap();
    mgm_put(
        &dev,
        &mut fs,
        &mut rng,
        ALGO_AES256,
        TOUCHPOLICY_ALWAYS,
        &[0x35; 32],
    )
    .unwrap();
    assert_eq!(can_enroll(&dev, &mut fs), Ok(false));
    assert_eq!(protect_mgm_key(&dev, &mut fs, &mut rng), Sw::OK);
    assert_eq!(can_enroll(&dev, &mut fs), Ok(true));
}

#[test]
fn slot_algorithm_needs_both_policy_bytes() {
    let mut fs = Fs::new(RamStorage::new());
    let slot = SLOT_SIGNATURE;
    let fid = key_fid(slot).get();
    let head = [ALGO_ECCP256, PINPOLICY_ALWAYS, TOUCHPOLICY_CACHED];
    fs.meta_add(fid, head.get(..2).unwrap()).unwrap();
    assert_eq!(algorithm(&mut fs, slot), Err(Sw::WRONG_DATA));
    fs.meta_add(fid, &head).unwrap();
    assert_eq!(algorithm(&mut fs, slot), Ok(ALGO_ECCP256));
}

#[test]
fn local_generation_rejects_legacy_and_mismatched_rsa_keys() {
    use rsk_rsa::vectors::{P1024_HEX, Q1024_HEX, hex};
    let key = rsk_rsa::rsa_from_pqe(RSA_PUB_EXP_BE, &hex(P1024_HEX), &hex(Q1024_HEX)).unwrap();
    let dev = device();
    let mut fs = Fs::new(RamStorage::new());
    let mut rng = Rand(0);
    scan_files(&dev, &mut fs, &mut rng).unwrap();
    assert_eq!(protect_mgm_key(&dev, &mut fs, &mut rng), Sw::OK);
    let slot = SLOT_SIGNATURE;
    for algo in [ALGO_RSA1024, ALGO_RSA2048] {
        let action = Action::Generate {
            algo,
            pin: PINPOLICY_ALWAYS,
            touch: TOUCHPOLICY_CACHED,
            replace: false,
            rsa: Some(&key),
        };
        assert_eq!(
            apply(&dev, &mut fs, &mut rng, slot, &DEFAULT_PIN, action),
            Err(Sw::WRONG_DATA)
        );
        assert!(!info::read_slot(&mut fs, slot).present);
    }
}

#[test]
fn signing_refuses_a_slot_whose_record_disagrees_with_its_key() {
    let dev = device();
    let mut fs = Fs::new(RamStorage::new());
    let mut rng = Rand(0);
    scan_files(&dev, &mut fs, &mut rng).unwrap();
    assert_eq!(protect_mgm_key(&dev, &mut fs, &mut rng), Sw::OK);
    let slot = SLOT_SIGNATURE;
    apply(
        &dev,
        &mut fs,
        &mut rng,
        slot,
        &DEFAULT_PIN,
        generate(ALGO_ECCP256, false),
    )
    .unwrap();
    fs.meta_add(
        key_fid(slot).get(),
        &[ALGO_ECCP384, PINPOLICY_ALWAYS, TOUCHPOLICY_CACHED],
    )
    .unwrap();
    assert_eq!(
        apply(
            &dev,
            &mut fs,
            &mut rng,
            slot,
            &DEFAULT_PIN,
            Action::SelfSign
        ),
        Err(Sw::WRONG_DATA)
    );
    assert!(!fs.try_has_data(cert_fid_for_slot(slot).unwrap()).unwrap());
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
    let dev = device();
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
    for action in [Action::DeleteCertificate, Action::SelfSign] {
        assert_eq!(
            apply(&dev, &mut fs, &mut rng, slot, &DEFAULT_PIN, action),
            Err(Sw::CONDITIONS_NOT_SATISFIED)
        );
    }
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
        let signature = match algo {
            ALGO_ECCP384 => "1.2.840.10045.4.3.3",
            ALGO_ED25519 => "1.3.101.112",
            _ => "1.2.840.10045.4.3.2",
        };
        assert_eq!(cert.signature_algorithm.algorithm.to_id_string(), signature);
        assert_eq!(cert.signature_algorithm, cert.tbs_certificate.signature);
        assert!(!cert.is_ca());
        assert_eq!(
            apply(
                &dev,
                &mut fs,
                &mut rng,
                slot,
                &DEFAULT_PIN,
                Action::SelfSign
            ),
            Err(Sw::CONDITIONS_NOT_SATISFIED)
        );
        assert_eq!(
            certificate(&mut fs, slot, &mut [0; MAX_OBJECT]).unwrap(),
            der
        );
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
