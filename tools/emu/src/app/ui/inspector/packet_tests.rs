// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

#[test]
fn masked_and_incomplete_bodies_never_enter_binary_views() {
    let mut row = json!({"protocol":"CTAPHID","length":4,"raw":"90 00 A1 01 02 ","masked":false});
    let bytes = complete(&row).unwrap();
    assert_eq!(diagnostic(&bytes).unwrap(), "{\n  1: 2\n}");
    assert!(frames(&bytes).contains("#0  ·  4 B"));
    row["masked"] = json!(true);
    assert!(complete(&row).is_none());
    row["masked"] = json!(false);
    for text in ["90 00 ** 01 02", "90 00 A1 01", "90 00 A1 01 02 00"] {
        row["raw"] = json!(text);
        assert!(complete(&row).is_none());
    }
    assert!(diagnostic(&[CTAPHID_CBOR, 0, 0xA1, 0x01]).is_none());
    assert!(diagnostic(&[CTAPHID_CBOR, 0, 0xA0, 0x00]).is_none());
    assert!(diagnostic(&[CTAPHID_CBOR, 0, 0x81, 0x41, 0xab]).is_some());
    let mut nested = vec![CTAPHID_CBOR, 0];
    nested.extend([0x81; 17]);
    nested.push(0);
    assert!(diagnostic(&nested).is_none());
    let mut long = vec![CTAPHID_CBOR];
    long.extend([0; 117]);
    assert!(frames(&long).contains("#2  ·  1 B"));
}

#[test]
fn masked_get_info_only_shows_public_decoded_fields() {
    let v = json!({"protocol":"CTAPHID","raw":"90 00 A2 01 80 17 ** ","masked":true,"decoded":{"versions":["FIDO_2_1"],"aaguid":"AB CD"},"private":"never copy this"});
    assert!(complete(&v).is_none());
    let text = public_fields(&v).unwrap();
    assert!(text.contains("1: [\"FIDO_2_1\"]"));
    assert!(text.contains("3: h'ABCD'"));
    assert!(!text.contains("never copy") && !text.contains("90 00"));
}

#[test]
fn switching_from_hid_to_ccid_cannot_show_a_card_packet_as_hid_frames() {
    let ctx = egui::Context::default();
    let row = json!({"protocol":"CCID","length":1,"raw":"80 01 00 00 00 00 00 00 00 00 01","masked":false});
    let _ = ctx.run(Default::default(), |ctx| {
        egui::CentralPanel::default().show(ctx, |ui| {
            let id = ui.id().with("packet-format");
            ui.data_mut(|d| d.insert_temp(id, Format::Frames));
            show(ui, &row);
            assert!(ui.data(|d| d.get_temp::<Format>(id)) == Some(Format::Fields));
        });
    });
}
