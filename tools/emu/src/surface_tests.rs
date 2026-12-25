// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

#[test]
fn only_panel_commands_reach_the_device() {
    for s in [
        "panel",
        "panel-read",
        "panel-release",
        "panel-touch 239 319 1",
        "panel-extend 239 319 1",
        "panel-wake up",
    ] {
        assert!(panel_command(s).is_ok(), "{s}");
    }
    for s in [
        "where",
        "usb-reset",
        "status",
        "begin",
        "panel-touch 240 0 1",
        "panel-extend 240 0 1",
        "panel-extend 10 10 0",
        "panel-touch 10 10 lift",
        "panel-touch 1 1 0",
        "panel-touch 0 320 2",
    ] {
        assert!(panel_command(s).is_err(), "{s}");
    }
}

#[test]
fn renewal_never_starts_or_moves_a_contact() {
    let (tx, pending) = mpsc::channel();
    let mut panel = Remote {
        start: Instant::now(),
        pending,
        point: None,
        contact: Contact::Fresh,
        wake: Rc::new(Cell::new(false)),
        published: Default::default(),
    };
    let submit = |panel: &mut Remote, cmd| {
        let (reply, rx) = mpsc::channel();
        tx.send((Instant::now(), parse(cmd).unwrap(), reply))
            .unwrap();
        panel.refresh(0, None);
        rx.recv().unwrap().unwrap()
    };
    assert_eq!(submit(&mut panel, "panel-extend 8 9 500"), "expired=touch");
    assert!(panel.sample().is_none());
    submit(&mut panel, "panel-touch 8 9 500");
    assert_eq!(submit(&mut panel, "panel-extend 8 9 600"), "held=touch");
    assert_eq!(submit(&mut panel, "panel-extend 9 9 600"), "expired=touch");
    assert_eq!(panel.sample().unwrap().x, 8);
    submit(&mut panel, "panel-release");
    assert!(panel.sample().is_none());
    submit(&mut panel, "panel-touch 8 9 500");
    assert_eq!(submit(&mut panel, "panel-extend 8 9 lift"), "held=touch");
    assert_eq!(submit(&mut panel, "panel-extend 8 9 600"), "expired=touch");
    assert_eq!(panel.sample().unwrap().y, 9);
    assert!(panel.sample().is_none());
    submit(&mut panel, "panel-touch 8 9 500");
    assert!(panel.sample().is_some());
    assert_eq!(submit(&mut panel, "panel-extend 8 9 lift"), "held=touch");
    assert_eq!(submit(&mut panel, "panel-extend 8 9 600"), "expired=touch");
    assert!(panel.sample().is_none());
}

#[test]
fn panel_reads_queued_before_and_after_first_poll_wake_the_same_executor() {
    use std::task::{Context, Wake};
    #[derive(Default)]
    struct Signal(AtomicBool);
    impl Wake for Signal {
        fn wake(self: Arc<Self>) {
            self.0.store(true, Ordering::Relaxed);
        }
    }
    let signal = Arc::new(Signal::default());
    let waker = Waker::from(signal.clone());
    let mut cx = Context::from_waker(&waker);
    let requests = Requests::default();
    let seen = Cell::new(0);
    requests.notify();
    let mut pump = std::pin::pin!(requests.pump(|| seen.set(seen.get() + 1)));
    assert!(pump.as_mut().poll(&mut cx).is_pending());
    assert_eq!(seen.get(), 1);
    requests.notify();
    assert!(signal.0.load(Ordering::Relaxed));
    assert!(pump.as_mut().poll(&mut cx).is_pending());
    assert!(pump.as_mut().poll(&mut cx).is_pending());
    assert_eq!(seen.get(), 2);
}
