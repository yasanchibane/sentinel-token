// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

fn board() -> Board {
    board_with_taps(Vec::new())
}

#[test]
fn live_display_paces_usb_without_advancing_panel_time() {
    let mut b = board_with_taps(vec![crate::taps::Tap::at(10, 10)]);
    let chip = b.chip.now_ns();
    b.pacing = Pacing::live(2_000_000_000);
    b.opts.clock = Clock::Usb;
    assert_eq!(b.bus_ns(), chip);
    let (rets, _) = mpsc::channel();
    b.request(Request::UsbipAttach { rets }, false);
    assert!(b.bus_ns() >= 2_000_000_000);
    assert_eq!(b.chip.now_ns(), chip);
    b.opts.clock = Clock::Cycles;
    assert_eq!(b.bus_ns(), chip);
}

#[test]
fn button_tracks_the_shared_led_and_releases_on_restart() {
    let mut b = board();
    let address = inspect::SRAM_BASE;
    for (state, waiting) in [
        (rsk_led::STATUS_PROCESSING, false),
        (rsk_led::STATUS_TOUCH, true),
    ] {
        b.chip.plant_sram(address, &[state]);
        b.indicate(b.chip.touch_indicator(address));
        assert_eq!(b.touch_asked, waiting);
    }
    b.power_up(None).unwrap();
    assert!(!b.touch_asked);
}

fn board_with_taps(taps: Vec<crate::taps::Tap>) -> Board {
    let image = std::env::temp_dir().join(format!(
        "rsk-emu-board-{}-{:?}.elf",
        std::process::id(),
        std::thread::current().id()
    ));
    let mut elf = [0; 52];
    elf[..6].copy_from_slice(&[0x7F, b'E', b'L', b'F', 1, 1]);
    std::fs::write(&image, elf).unwrap();
    let result = Board::new(Options {
        clock: Clock::Cycles,
        image: image.clone(),
        rom: None,
        store: None,
        host: "127.0.0.1".into(),
        fido_port: 0,
        ccid_port: 0,
        usb: None,
        touch: false,
        seed: Some(vec![0; 32]),
        serial: *b"RSKEMU\0\x01",
        trace: false,
        inspect_port: None,
        display: !taps.is_empty(),
        headless: true,
        panel_socket: None,
        taps,
        taps_port: None,
    });
    std::fs::remove_file(image).unwrap();
    result.unwrap()
}

#[test]
fn local_first_attach_keeps_the_boot_but_detach_still_cycles_power() {
    for mut b in [board(), board_with_taps(vec![crate::taps::Tap::at(10, 10)])] {
        first_attach(&mut b);
    }
}

fn first_attach(b: &mut Board) {
    b.opts.clock = Clock::Usb;
    b.local_usb = true;
    b.pacing = Pacing::Startup;
    let mut descriptor = vec![0; 18];
    descriptor[..2].copy_from_slice(&[18, 1]);
    let dev = Device::new(descriptor, vec![9, 2, 9, 0, 0, 1, 0, 128, 50]).unwrap();
    b.configure = b.next_report(dev.clone(), Vec::new(), 0);
    assert!(matches!(b.configure, Configure::AwaitingHost));
    assert!(matches!(b.pacing, Pacing::Live { .. }));
    assert!(b.fido_in.is_none());
    let (rets, _) = mpsc::channel();
    assert_eq!(b.request(Request::UsbipAttach { rets }, false), None);
    assert!(matches!(b.configure, Configure::Idle));
    assert!(matches!(b.owner, Owner::Usbip { .. }));
    assert_eq!(b.device.as_ref().unwrap().config, dev.config);
    assert_eq!(
        b.request(Request::UsbipDetach, false),
        Some(End::PowerCycle)
    );
    b.power_up(None).unwrap();
    assert!(matches!(b.pacing, Pacing::Live { base_ns: 0, .. }));
    b.configure = b.next_report(dev, Vec::new(), 0);
    assert!(matches!(b.configure, Configure::SetConfig { .. }));
    let (rets, _) = mpsc::channel();
    assert_eq!(
        b.request(Request::UsbipAttach { rets }, false),
        Some(End::PowerCycle)
    );
}

#[test]
fn startup_uses_chip_time_until_display_on_and_never_resets_the_live_clock() {
    let mut b = board_with_taps(vec![crate::taps::Tap::at(10, 10)]);
    b.pacing = Pacing::Startup;
    b.chip.step(64).unwrap();
    let now = b.chip.now_ns();
    assert!(now > 0);
    assert_eq!(b.wall_ns(), now);
    b.chip.panel.as_mut().unwrap().enabled = true;
    assert_eq!(b.ahead_ns(), 0);
    assert!(matches!(b.pacing, Pacing::Live { base_ns, .. } if base_ns == now));
    b.chip.step(64).unwrap();
    b.start_live_clock();
    assert!(matches!(b.pacing, Pacing::Live { base_ns, .. } if base_ns == now));
}

#[test]
fn early_input_and_bootloader_entry_end_accelerated_startup() {
    let mut b = board();
    b.pacing = Pacing::Startup;
    b.request(Request::Touch(String::new()), false);
    assert!(matches!(b.pacing, Pacing::Live { .. }));
    b.pacing = Pacing::Startup;
    b.stopped(Stop::Nsboot(String::new()));
    assert!(matches!(b.pacing, Pacing::Live { .. }));
}

#[test]
fn owner_bootsel_keeps_a_delayed_rom_reboot_alive_after_detach() {
    let mut b = board();
    assert_eq!(b.chip.rom_serial(), 0x0100_554D_454B_5352);
    assert_eq!(b.request(Request::Boot { bootsel: true }, false), None);
    b.managed_usb = true;
    assert_eq!(
        b.request(Request::Boot { bootsel: true }, false),
        Some(End::Warm { bootsel: true })
    );
    assert!(std::mem::take(&mut b.boot_reply));
    b.boot_mode = BootMode::UsbBootloader;
    let (rets, _) = mpsc::channel();
    assert_eq!(
        b.request(Request::UsbipAttach { rets }, false),
        Some(End::Warm { bootsel: true })
    );
    assert_eq!(b.request(Request::Boot { bootsel: false }, false), None);
    assert!(!b.boot_reply);
    assert_eq!(b.request(Request::UsbipDetach, false), None);
    assert!(matches!(b.owner, Owner::Sockets));
    assert_eq!(
        b.request(Request::Boot { bootsel: false }, false),
        Some(End::PowerCycle)
    );
}

#[test]
fn transport_handover_preserves_bootloader_but_a_replug_cold_boots() {
    let mut board = board();
    for (mode, expected) in [
        (BootMode::Image, End::PowerCycle),
        (BootMode::UsbBootloader, End::Warm { bootsel: true }),
    ] {
        board.boot_mode = mode;
        let (rets, _) = mpsc::channel();
        assert_eq!(
            board.request(Request::UsbipAttach { rets }, false),
            Some(expected)
        );
        assert!(matches!(board.owner, Owner::Usbip { .. }));
        let expected = board.boot_mode.handover();
        assert_eq!(board.request(Request::UsbipDetach, false), Some(expected));
        assert!(matches!(board.owner, Owner::Sockets));
        let (done, _) = mpsc::channel();
        assert_eq!(
            board.request(Request::Replug { done }, false),
            Some(End::PowerCycle)
        );
    }
    board.bootsel = true;
    assert!(matches!(
        board.stopped(Stop::Nsboot(String::new())),
        Flow::Run
    ));
    assert!(matches!(board.boot_mode, BootMode::UsbBootloader));
    assert!(!board.bootsel);
    board.announced = true;
    board.power_up(None).unwrap();
    assert!(matches!(board.boot_mode, BootMode::Image));
    assert!(!board.announced);
}

#[test]
fn an_expired_panel_contact_cannot_be_extended() {
    let mut board = board_with_taps(vec![crate::taps::Tap::at(10, 10)]);
    let input = board.display_input.clone().unwrap();
    input.lock().unwrap().pad = None;
    let touch = |x, extend| Command::PanelTouch {
        x,
        y: 10,
        finger: if extend {
            Finger::Extend(50)
        } else {
            Finger::Press(50)
        },
    };
    assert_eq!(
        board.inspect(touch(10, true), false).unwrap(),
        "expired=touch"
    );
    assert_eq!(
        board.inspect(touch(10, false), false).unwrap(),
        "held=touch"
    );
    assert_eq!(board.inspect(touch(10, true), false).unwrap(), "held=touch");
    assert_eq!(
        board.inspect(touch(11, true), false).unwrap(),
        "expired=touch"
    );
    board.inspect(Command::PanelRelease, false).unwrap();
    assert_eq!(
        board.inspect(touch(10, true), false).unwrap(),
        "expired=touch"
    );
}

#[test]
fn a_tap_script_owns_the_finger_across_an_image_reboot() {
    let mut board = board_with_taps(vec![crate::taps::Tap::at(10, 10)]);
    let input = board.display_input.clone().unwrap();
    assert!(input.lock().unwrap().pad.is_some());
    assert_eq!(
        board.inspect(
            Command::PanelTouch {
                x: 10,
                y: 10,
                finger: Finger::Press(800),
            },
            false
        ),
        Err("scripted pad owns the touch input".into())
    );
    board.power_up(None).unwrap();
    assert!(Arc::ptr_eq(board.chip.touch.as_ref().unwrap(), &input));
    assert!(input.lock().unwrap().pad.is_some());
    assert_eq!(
        board.inspect(Command::PanelRelease, false),
        Err("scripted pad owns the touch input".into())
    );
}

#[test]
fn panel_distinguishes_the_export_boot_from_the_usb_host_boot() {
    let mut b = board_with_taps(vec![crate::taps::Tap::at(10, 10)]);
    let before = b.inspect(Command::Panel, false).unwrap();
    assert!(before.contains("usb_host=false power_ups=1"));
    b.opts.panel_socket = Some("screen".into());
    let input = b.display_input.clone().unwrap();
    input.lock().unwrap().hold(10, 10, u64::MAX);
    assert!(
        b.inspect(Command::Panel, false)
            .unwrap()
            .contains("touch_pending=true")
    );
    let (rets, _) = mpsc::channel();
    assert_eq!(
        b.request(Request::UsbipAttach { rets }, false),
        Some(End::PowerCycle)
    );
    b.power_up(None).unwrap();
    let after = b.inspect(Command::Panel, false).unwrap();
    assert!(after.contains("usb_host=true power_ups=2"));
    assert!(after.contains("touch_pending=false"));
    assert_eq!(input.lock().unwrap().point, None);
}

#[test]
fn redirected_reset_keeps_power_and_invalidates_the_button() {
    let mut b = board();
    let (rets, _) = mpsc::channel();
    b.request(Request::UsbipAttach { rets }, false);
    b.touch_asked = true;
    let boots = b.power_ups;
    assert_eq!(b.request(Request::UsbReset, false), None);
    assert!(!b.touch_asked);
    assert_eq!(boots, b.power_ups);
    assert!(matches!(b.owner, Owner::Usbip { .. }));
}
