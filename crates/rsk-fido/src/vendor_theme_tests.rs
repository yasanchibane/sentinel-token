// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

const VALID: [u8; 16] = [
    1, 21, 22, 36, 27, 29, 45, 37, 39, 57, 214, 218, 241, 130, 180, 246,
];

struct Panel {
    confirm: bool,
    prompts: usize,
}

impl UserPresence for Panel {
    fn request(&mut self, _: crate::Confirm<'_>) -> Presence {
        self.prompts += 1;
        if self.confirm {
            Presence::Confirmed
        } else {
            Presence::Timeout
        }
    }
    fn uv_available(&self) -> bool {
        true
    }
}

#[test]
fn theme_load_requires_exactly_one_complete_record() {
    let (mut fs, _, _) = setup();
    assert_eq!(display_theme::load(&mut fs), Ok(None));
    let mut extended = VALID.to_vec();
    extended.push(0);
    for len in 1..=extended.len() {
        fs.put(display_theme::EF_THEME, &extended[..len]).unwrap();
        let expected = if len == VALID.len() {
            Ok(Some(VALID))
        } else {
            Err(rsk_sdk::error::Error::WrongLength)
        };
        assert_eq!(
            display_theme::load(&mut fs),
            expected,
            "stored length {len}"
        );
    }
}

#[test]
fn theme_accepts_inclusive_channel_limits_and_rejects_the_next_step() {
    let mut block = VALID;
    block[1..10].fill(63);
    block[10..13].fill(176);
    block[13..].copy_from_slice(&[166; 3]);
    assert_eq!(
        display_theme::decode(&block),
        Some([[63; 3], [63; 3], [63; 3], [176; 3], [166; 3]])
    );
    for i in 1..block.len() {
        let mut bad = block;
        if i < 10 {
            bad[i] += 1;
        } else {
            bad[i] -= 1;
        }
        assert_eq!(display_theme::decode(&bad), None, "byte {i}");
    }
    block[13] += 1;
    assert_eq!(display_theme::decode(&block), None);
}

#[test]
fn theme_requires_the_panel_and_confirmation_and_round_trips() {
    let (mut fs, mut rng, mut st) = setup();
    let mut panel = Panel {
        confirm: false,
        prompts: 0,
    };
    let mut out = [0; 96];
    let mut req = [0; 96];
    let n = config_read_req(CONFIG_TARGET_THEME, &mut req);
    assert_eq!(
        call(
            &mut fs,
            &mut rng,
            &mut st,
            &mut AlwaysConfirm,
            &req[..n],
            &mut out
        ),
        Err(CtapError::InvalidParameter)
    );
    assert_eq!(
        call(&mut fs, &mut rng, &mut st, &mut panel, &req[..n], &mut out),
        Ok(3)
    );
    assert_eq!(&out[..3], &[0xa1, 1, 0x40]);
    let n = config_write_req(CONFIG_TARGET_THEME, &VALID, false, &mut req);
    assert_eq!(
        call(
            &mut fs,
            &mut rng,
            &mut st,
            &mut AlwaysConfirm,
            &req[..n],
            &mut out
        ),
        Err(CtapError::InvalidParameter)
    );
    assert_eq!(
        call(&mut fs, &mut rng, &mut st, &mut panel, &req[..n], &mut out),
        Err(CtapError::OperationDenied)
    );
    assert_eq!(display_theme::load(&mut fs).unwrap(), None);
    panel.confirm = true;
    assert_eq!(
        call(&mut fs, &mut rng, &mut st, &mut panel, &req[..n], &mut out),
        Ok(0)
    );
    let generation = fs.write_gen();
    assert_eq!(
        call(&mut fs, &mut rng, &mut st, &mut panel, &req[..n], &mut out),
        Ok(0)
    );
    assert_eq!(fs.write_gen(), generation);
    let n = config_read_req(CONFIG_TARGET_THEME, &mut req);
    let count = call(&mut fs, &mut rng, &mut st, &mut panel, &req[..n], &mut out).unwrap();
    let mut decoder = Decoder::new(&out[..count]);
    assert_eq!(decoder.map().unwrap(), Some(1));
    assert_eq!(decoder.u8().unwrap(), 1);
    assert_eq!(decoder.bytes().unwrap(), VALID);
    assert_eq!(panel.prompts, 3);
}

#[test]
fn theme_checks_pin_lock_and_colors_before_writing() {
    let (mut fs, mut rng, mut st) = setup();
    let mut panel = Panel {
        confirm: true,
        prompts: 0,
    };
    let mut out = [0; 32];
    let mut req = [0; 96];
    for (index, value) in [
        (0, 2),
        (1, 64),
        (4, 64),
        (9, 64),
        (10, 175),
        (13, 255),
        (14, 0),
    ] {
        let mut bad = VALID;
        bad[index] = value;
        let n = config_write_req(CONFIG_TARGET_THEME, &bad, false, &mut req);
        assert_eq!(
            call(&mut fs, &mut rng, &mut st, &mut panel, &req[..n], &mut out),
            Err(CtapError::InvalidParameter)
        );
    }
    for n in [0, 15, 17] {
        let len = config_write_req(CONFIG_TARGET_THEME, &[1; 17][..n], false, &mut req);
        assert_eq!(
            call(
                &mut fs,
                &mut rng,
                &mut st,
                &mut panel,
                &req[..len],
                &mut out
            ),
            Err(CtapError::InvalidLength)
        );
    }
    let n = config_write_req(CONFIG_TARGET_THEME, &VALID, false, &mut req);
    fs.put(EF_PIN, &[8, 4, 1]).unwrap();
    assert_eq!(
        call(&mut fs, &mut rng, &mut st, &mut panel, &req[..n], &mut out),
        Err(CtapError::PuatRequired)
    );
    let mut lock = std::vec![0x0a, 16];
    lock.extend_from_slice(&[0xa5; 16]);
    rsk_devconf::persist_touched(&[0; 4], &mut fs, &lock).unwrap();
    assert_eq!(
        call(&mut fs, &mut rng, &mut st, &mut panel, &req[..n], &mut out),
        Err(CtapError::NotAllowed)
    );
    assert_eq!(panel.prompts, 0);
    assert_eq!(display_theme::load(&mut fs).unwrap(), None);
}
