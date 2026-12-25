// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

#[test]
fn autosave_is_private_to_the_edited_profile_and_cannot_recreate_or_overwrite_a_conflict() {
    let dir = tempfile::tempdir().unwrap();
    let cat = Catalog::at(dir.path().join("library")).unwrap();
    let initial = "version=1\n[piv]\npin={secret='test-pin'}";
    let next = "version=1\n[led]\nbrightness=42";
    let id = cat.save_profile("desk", initial, None).unwrap();
    assert!(cat.save_profile("DESK", next, None).is_err());
    let last = Some((id.as_str(), "desk", initial));
    assert_eq!(cat.save_profile("desk-2", next, last).unwrap(), id);
    assert!(cat.save_profile("desk", initial, last).is_err());
    let entry = cat.find(Kind::Profile, "desk-2").unwrap();
    assert_eq!(
        fs::read_to_string(entry.dir.join("profile.toml")).unwrap(),
        next
    );
    cat.remove_entry(Kind::Profile, &id).unwrap();
    assert!(
        cat.save_profile("desk-2", initial, Some((&id, "desk-2", next)))
            .is_err()
    );
}
#[test]
fn autosave_excludes_literal_credentials_and_invalid_edits() {
    let dir = tempfile::tempdir().unwrap();
    let cat = Catalog::at(dir.path().join("library")).unwrap();
    for body in [
        "[fido]\npin='001234'",
        "[piv]\npuk='00123456'",
        "[openpgp]\nadmin_pin='12345678'",
        "[oath]\npassword='sample'",
        "[otp]\nslot1='0000000000000000000000000000000000000000'",
        "[build]\nboard='bad'",
    ] {
        assert!(
            cat.save_profile("test", &format!("version=1\n{body}"), None)
                .is_err()
        );
    }
    assert!(cat.entries(Kind::Profile).unwrap().is_empty());
}
