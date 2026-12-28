// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

#![allow(clippy::unwrap_used, reason = "fixed test fixtures")]
use super::*;
use rsk_fs::storage::ram::RamStorage;
struct Decline;
impl rsk_sdk::UserPresence for Decline {
    fn request(&mut self, _: rsk_sdk::Confirm<'_>) -> rsk_sdk::Presence {
        rsk_sdk::Presence::Declined
    }
}

struct Rand(u8);
impl Rng for Rand {
    fn fill(&mut self, out: &mut [u8]) {
        self.0 = self.0.wrapping_add(1);
        out.fill(self.0);
    }
}
const ADMIN: &[u8] = PW3_DEFAULT;
const USER: &[u8] = PW1_DEFAULT;
fn device() -> Device<'static> {
    Device {
        serial_hash: &[1; 32],
        serial_id: &[2; 8],
        otp_key: None,
        latched: false,
    }
}
#[test]
fn offline_card() {
    for algo in [Algorithm::Curve25519, Algorithm::P256, Algorithm::P384] {
        let mut fs = Fs::new(RamStorage::new());
        let dev = device();
        let mut rng = Rand(0);
        let setup = || Action::Set {
            algo,
            time: 1704067200,
            touch: Touch::On,
        };
        assert!(apply(&dev, &mut fs, &mut rng, b"12345679", setup()).is_err());
        assert!(!fs.has_key(EF_PK_SIG));
        apply(&dev, &mut fs, &mut rng, ADMIN, setup()).unwrap();
        assert!(apply(&dev, &mut fs, &mut rng, ADMIN, setup()).is_err());
        let mut public = [0; PUBLIC_MAX];
        let size = public_key(&mut fs, Role::Decrypt, &mut public).unwrap();
        let kdf = if matches!(algo, Algorithm::P384) {
            [3, 1, 9, 8]
        } else {
            [3, 1, 8, 7]
        };
        assert!(public.get(..size).unwrap().ends_with(&kdf));
        let mut deny = Decline;
        assert_eq!(
            certificate(&dev, &mut fs, &mut rng, ADMIN, USER, b"Test", &mut deny),
            Err(Sw::SECURE_MESSAGE_EXEC_ERROR)
        );
        assert!(!fs.has_data(EF_CH_1));
        assert_eq!(crate::info::read_info(&mut fs).sig_count, 0);
        let mut yes = rsk_sdk::AlwaysConfirm;
        for invalid in [b"".as_slice(), b"bad\nname", &[b'a'; 65]] {
            assert_eq!(
                certificate(&dev, &mut fs, &mut rng, ADMIN, USER, invalid, &mut yes),
                Err(Sw::WRONG_DATA)
            );
        }
        assert_eq!(crate::info::read_info(&mut fs).sig_count, 0);
        assert_eq!(
            certificate(&dev, &mut fs, &mut rng, ADMIN, USER, &[b'x'; 64], &mut deny),
            Err(Sw::SECURE_MESSAGE_EXEC_ERROR)
        );
        let uid = b"RS-Key <test@example.org>";
        certificate(&dev, &mut fs, &mut rng, ADMIN, USER, uid, &mut yes).unwrap();
        let mut buf = [0; CERT_MAX];
        let n = fs.read(EF_CH_1, &mut buf).unwrap();
        assert_eq!(crate::info::read_info(&mut fs).sig_count, 3);
        assert!(n > 350);
        assert_eq!(buf[0], 0xc6);
        let mut packets = buf.get(..n).unwrap();
        for tag in [0xc6, 0xcd, 0xc2, 0xce, 0xc2, 0xce, 0xc2] {
            let (header, rest) = packets.split_first_chunk::<2>().unwrap();
            assert_eq!(header[0], tag);
            let len = usize::from(header[1]);
            assert!(len < 192);
            let (body, next) = rest.split_at_checked(len).unwrap();
            if tag == 0xcd {
                assert_eq!(body, uid);
            } else if tag == 0xc2 {
                // Skip the hashed fields, issuer and two digest bytes. EC signatures have two MPIs.
                let mut values = body.get(29..).unwrap();
                for _ in 0..2 {
                    let (bits, rest) = values.split_first_chunk::<2>().unwrap();
                    let bits = usize::from(u16::from_be_bytes(*bits));
                    assert!((1..=384).contains(&bits));
                    values = rest.get(bits.div_ceil(8)..).unwrap();
                }
                assert!(values.is_empty());
            } else {
                assert_eq!(body.first(), Some(&4));
            }
            packets = next;
        }
        assert!(packets.is_empty());
        assert!(apply(&dev, &mut fs, &mut rng, ADMIN, Action::Delete(Role::Sign)).is_err());
        apply(&dev, &mut fs, &mut rng, ADMIN, Action::DeleteCertificate).unwrap();
        apply(&dev, &mut fs, &mut rng, ADMIN, Action::Delete(Role::Sign)).unwrap();
        assert!(!fs.has_key(EF_PK_SIG));
    }
}

#[test]
fn certificate_requires_locally_generated_subkeys() {
    let dev = device();
    let mut fs = Fs::new(RamStorage::new());
    let mut rng = Rand(0);
    let setup = Action::Set {
        algo: Algorithm::P256,
        time: 1,
        touch: Touch::On,
    };
    apply(&dev, &mut fs, &mut rng, ADMIN, setup).unwrap();
    origin::mark(&mut fs, EF_PK_DEC, origin::ORIGIN_IMPORTED).unwrap();
    let mut yes = rsk_sdk::AlwaysConfirm;
    assert_eq!(
        certificate(&dev, &mut fs, &mut rng, ADMIN, USER, b"Test", &mut yes),
        Err(Sw::CONDITIONS_NOT_SATISFIED)
    );
    assert_eq!(crate::info::read_info(&mut fs).sig_count, 0);
    assert!(!fs.has_data(EF_CH_1));
}

#[test]
fn local_generation_checks_the_timestamp_and_requested_key_size() {
    for (algo, bits) in [
        (Algorithm::Rsa2048, Some(2048)),
        (Algorithm::Rsa3072, Some(3072)),
        (Algorithm::Rsa4096, Some(4096)),
        (Algorithm::P256, None),
    ] {
        assert_eq!(algo.rsa_bits(), bits);
    }
    let dev = device();
    let mut fs = Fs::new(RamStorage::new());
    let mut rng = Rand(0);
    for (algo, time) in [(Algorithm::P256, 0), (Algorithm::Rsa2048, 1)] {
        let action = Action::Generate {
            role: Role::Sign,
            algo,
            time,
            touch: Touch::On,
            rsa: None,
        };
        assert_eq!(
            apply(&dev, &mut fs, &mut rng, ADMIN, action),
            Err(Sw::WRONG_DATA)
        );
        assert!(!fs.has_key(EF_PK_SIG));
        assert!(!fs.has_data(EF_TS_SIG));
    }
}

#[test]
fn admin_check_and_touch_policy_follow_the_selected_slot() {
    let dev = device();
    let mut fs = Fs::new(RamStorage::new());
    let mut rng = Rand(0);
    assert!(verify_admin(&dev, &mut fs, &mut rng, b"00000000").is_err());
    verify_admin(&dev, &mut fs, &mut rng, ADMIN).unwrap();
    for (touch, mode) in [
        (Touch::On, 1),
        (Touch::Off, 0),
        (Touch::Permanent, UIF_PERMANENT),
    ] {
        apply(
            &dev,
            &mut fs,
            &mut rng,
            ADMIN,
            Action::Touch(Role::Decrypt, touch),
        )
        .unwrap();
        let mut policy = [0; 2];
        assert_eq!(fs.read(EF_UIF_DEC, &mut policy), Some(2));
        assert_eq!(policy, [mode, 0x20]);
    }
}

#[test]
fn a_single_remaining_public_record_keeps_a_slot_occupied() {
    let dev = device();
    let mut fs = Fs::new(RamStorage::new());
    prepare(&dev, &mut fs, &mut Rand(0)).unwrap();
    let role = Role::Sign;
    for fid in [EF_PB_SIG, EF_FP_SIG, EF_TS_SIG] {
        assert_eq!(vacant(&mut fs, role, Touch::On), Ok(()));
        fs.put(fid, &[1]).unwrap();
        assert_eq!(
            vacant(&mut fs, role, Touch::On),
            Err(Sw::CONDITIONS_NOT_SATISFIED)
        );
        fs.force_delete(fid).unwrap();
    }
}

#[test]
fn a_certificate_or_an_rsa_request_independently_blocks_bulk_generation() {
    let dev = device();
    let mut fs = Fs::new(RamStorage::new());
    let mut rng = Rand(0);
    prepare(&dev, &mut fs, &mut rng).unwrap();
    for algo in [Algorithm::Rsa2048, Algorithm::P256] {
        if matches!(algo, Algorithm::P256) {
            fs.put(EF_CH_1, b"existing").unwrap();
        }
        let action = Action::Set {
            algo,
            time: 1,
            touch: Touch::On,
        };
        assert_eq!(
            apply(&dev, &mut fs, &mut rng, ADMIN, action),
            Err(Sw::CONDITIONS_NOT_SATISFIED)
        );
        assert!(ROLES.iter().all(|role| !fs.has_key(role.key())));
    }
}

#[test]
fn cardholder_fields_write_only_their_own_records() {
    let mut fs = Fs::new(RamStorage::new());
    let dev = device();
    let mut rng = Rand(0);
    for action in [
        Action::Name(b"Example"),
        Action::Login(b"test"),
        Action::Language(b"en"),
    ] {
        apply(&dev, &mut fs, &mut rng, ADMIN, action).unwrap();
    }
    for invalid in [b"e".as_slice(), b"ENG", b"eN", b"eng"] {
        assert_eq!(
            apply(&dev, &mut fs, &mut rng, ADMIN, Action::Language(invalid)),
            Err(Sw::WRONG_DATA)
        );
    }
    for (fid, value) in [
        (EF_CH_NAME, b"Example".as_slice()),
        (EF_LOGIN_DATA, b"test"),
        (EF_LANG_PREF, b"en"),
    ] {
        let mut buf = [0; 32];
        let n = fs.read(fid, &mut buf).unwrap();
        assert_eq!(buf.get(..n), Some(value));
    }
}

#[test]
fn both_pin_fields_can_reach_the_card_limit_in_one_change() {
    let dev = device();
    let mut fs = Fs::new(RamStorage::new());
    let mut rng = Rand(0);
    let old = [b'2'; PIN_MAX_LEN];
    let new = [b'3'; PIN_MAX_LEN];
    apply(&dev, &mut fs, &mut rng, USER, Action::ChangeUser(&old)).unwrap();
    apply(&dev, &mut fs, &mut rng, &old, Action::ChangeUser(&new)).unwrap();
    login(&dev, &mut fs, &mut rng, PW1_MODE81, &new).unwrap();
}

#[test]
fn offline_recovery_changes_only_the_selected_secret() {
    let mut fs = Fs::new(RamStorage::new());
    let dev = device();
    let mut rng = Rand(0);
    let mut run = |code: &[u8], action| apply(&dev, &mut fs, &mut rng, code, action);
    run(USER, Action::ChangeUser(b"135791")).unwrap();
    assert!(run(USER, Action::ChangeUser(b"234567")).is_err());
    run(ADMIN, Action::ChangeAdmin(b"13579113")).unwrap();
    assert!(run(ADMIN, Action::ResetCode(b"02468024")).is_err());
    run(b"13579113", Action::ResetCode(b"02468024")).unwrap();
    assert_eq!(
        run(b"0246802", Action::Recover(USER)),
        Err(Sw::WRONG_LENGTH)
    );
    assert!(run(b"02468025", Action::Recover(USER)).is_err());
    run(b"02468024", Action::Recover(USER)).unwrap();
    run(USER, Action::ChangeUser(b"135791")).unwrap();
    run(b"13579113", Action::ResetCode(&[])).unwrap();
    assert_eq!(
        run(b"02468024", Action::Recover(USER)),
        Err(Sw::WRONG_LENGTH)
    );
    run(b"13579113", Action::Unblock(USER)).unwrap();
    login(&dev, &mut fs, &mut rng, PW1_MODE81, USER).unwrap();
}

#[test]
fn offline_card_preserves_permanent_touch_and_never_partially_fills_an_occupied_set() {
    let mut fs = Fs::new(RamStorage::new());
    let dev = device();
    let mut rng = Rand(0);
    let algo = Algorithm::Curve25519;
    let role = Role::Authenticate;
    let time = 1704067200;
    apply(
        &dev,
        &mut fs,
        &mut rng,
        ADMIN,
        Action::Generate {
            role,
            algo,
            time,
            touch: Touch::Permanent,
            rsa: None,
        },
    )
    .unwrap();
    assert!(
        apply(
            &dev,
            &mut fs,
            &mut rng,
            ADMIN,
            Action::Touch(role, Touch::Off)
        )
        .is_err()
    );
    assert!(
        apply(
            &dev,
            &mut fs,
            &mut rng,
            ADMIN,
            Action::Set {
                algo,
                time,
                touch: Touch::On
            }
        )
        .is_err()
    );
    assert!(!fs.has_key(EF_PK_SIG));
    assert!(!fs.has_key(EF_PK_DEC));
    assert!(fs.has_key(EF_PK_AUT));
    apply(&dev, &mut fs, &mut rng, ADMIN, Action::Delete(role)).unwrap();
    assert!(
        apply(
            &dev,
            &mut fs,
            &mut rng,
            ADMIN,
            Action::Set {
                algo,
                time,
                touch: Touch::On
            }
        )
        .is_err()
    );
    assert!(!fs.has_key(EF_PK_SIG));
    apply(
        &dev,
        &mut fs,
        &mut rng,
        ADMIN,
        Action::Generate {
            role,
            algo,
            time,
            touch: Touch::Permanent,
            rsa: None,
        },
    )
    .unwrap();
    fs.put(EF_KDF, &[0x81, 1, 3]).unwrap();
    assert!(apply(&dev, &mut fs, &mut rng, ADMIN, Action::Delete(role)).is_err());
    assert!(fs.has_key(EF_PK_AUT));
}
