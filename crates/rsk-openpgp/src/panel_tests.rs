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
    assert!(run(b"02468025", Action::Recover(USER)).is_err());
    run(b"02468024", Action::Recover(USER)).unwrap();
    run(USER, Action::ChangeUser(b"135791")).unwrap();
    run(b"13579113", Action::ResetCode(&[])).unwrap();
    assert!(run(b"02468024", Action::Recover(USER)).is_err());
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
