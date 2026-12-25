// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
#[test]
fn inspecting_a_command_cannot_display_an_unrelated_live_screen() {
    let mut view = Inspector::live(&json!({"session":"a"}));
    let events = [
        "usb-request",
        "waiting",
        "confirmed",
        "usb-response",
        "disconnected",
    ];
    for (i, event) in events.iter().enumerate() {
        view.append(&[json!({"session":"a","seq":i+1,"ms":20*i,"event":event,"usb":i<4,"protocol":"CCID","applet":"PIV","operation":"Select"})]).unwrap();
    }
    view.filter();
    assert!(view.following());
    for (index, phase) in [
        Phase::Request,
        Phase::Waiting,
        Phase::Pressed,
        Phase::Response,
        Phase::Disconnected,
    ]
    .into_iter()
    .enumerate()
    {
        view.select(index);
        assert!(!view.following());
        assert_eq!(Phase::at(&view.rows[index]), phase);
    }
    view.latest();
    view.category = Some("CCID");
    assert!(!view.following());
    assert_eq!(
        Phase::at(&json!({"event":"waiting","gap":5})),
        Phase::Unknown
    );
}

#[test]
fn historical_screen_only_names_the_recorded_prompt() {
    let mut event = json!({"event":"prompt","after":{"waiting":true,"screen":"onboarding"}});
    assert_eq!(Phase::at(&event).lcd_status(&event), "Onboarding");
    event["after"]["screen"] = Value::Null;
    assert_eq!(Phase::at(&event).lcd_status(&event), "");
    event["event"] = json!("usb-response");
    event["status_code"] = json!("9000");
    assert_eq!(Phase::at(&event).lcd_status(&event), "9000");
}

#[test]
fn the_selected_event_recovers_only_a_continuous_prompt_or_a_known_tab() {
    use panel::{Tab, View};
    let mut history = Inspector::live(&json!({"session":"a"}));
    for (i, purpose) in ["onboarding", "hold", "save", "allow", "device"]
        .iter()
        .enumerate()
    {
        let start = history.rows.len();
        let seq = i * 3 + 1;
        history.append(&[
            json!({"session":"a","seq":seq,"ms":seq,"event":"prompt","purpose":purpose,"request":"q"}),
            json!({"session":"a","seq":seq+1,"ms":seq+1,"event":"input","action":"press","request":"q"}),
            json!({"session":"a","seq":seq+2,"ms":seq+2,"event":"prompt-closed","request":"q"}),
        ]).unwrap();
        let expected = [
            Some(View::Onboard),
            Some(View::Hold),
            Some(View::Save),
            Some(View::Allow),
            None,
        ][i];
        for index in start..start + 2 {
            history.select(index);
            assert_eq!(history.reconstruction(), expected);
        }
        history.select(start + 2);
        assert!(history.reconstruction().is_none());
    }
    history
        .append(&[json!({"session":"a","seq":16,"ms":16,"event":"display","tab":"apps"})])
        .unwrap();
    history.select(15);
    assert_eq!(history.reconstruction(), Some(View::Tab(Tab::Apps)));
    history.rows[15]["gap"] = json!(2);
    assert!(history.reconstruction().is_none());
}
