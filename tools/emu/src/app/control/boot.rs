// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use profile::Usb;

#[derive(Clone, Copy, PartialEq, Eq)]
pub(super) enum Boot {
    Firmware,
    Rom(u64),
    Returning,
}

impl Boot {
    pub(super) fn in_rom(self) -> bool {
        matches!(self, Self::Rom(_))
    }

    fn published(mode: &str) -> Result<Self> {
        match mode {
            "firmware" => Ok(Self::Firmware),
            _ => Ok(Self::Rom(
                u64::from_str_radix(mode, 16).context("invalid ROM serial")?,
            )),
        }
    }
}

impl Owner {
    pub(super) fn active_usb(&self) -> Usb {
        let Boot::Rom(serial) = self.boot_mode else {
            return self.build.usb.clone();
        };
        Usb {
            vid: Some(profile::BOOTSEL_IDS.0),
            pid: Some(profile::BOOTSEL_IDS.1),
            serial: Some(format!("{serial:016X}")),
            interfaces: Some(vec!["msc".into(), "picoboot".into()]),
            ..Usb::default()
        }
    }

    pub(super) fn panel_active(&self) -> bool {
        self.build.display && !self.boot_mode.in_rom()
    }

    pub(super) fn boot_actions(&self) -> Vec<&'static str> {
        let mut actions = vec![
            "status",
            "capabilities",
            "events",
            "prompt",
            "stop",
            "record",
            "stop-recording",
            "yield",
            "take-control",
        ];
        if !self.external || !self.connected {
            actions.push("power-cycle");
        }
        if !self.external && self.exported {
            actions.extend(["connect", "disconnect"]);
        }
        actions
    }

    pub(super) fn boot_status(&self, row: &mut Value) {
        if self.options.backend != Backend::Picoem {
            return;
        }
        let rom = self.boot_mode.in_rom();
        row["bootloader"] = json!(rom);
        if rom {
            row["interfaces"] = json!(self.active_usb().interfaces);
            row["panel"] = json!(false);
            row["button"] = Value::Null;
            row["keyboard"] = json!(false);
        }
    }

    pub(super) fn switch_boot(&mut self, rom: bool) -> Result<()> {
        ensure!(
            !self.external || !self.connected,
            "busy: detach the USB/IP client first"
        );
        ensure!(self.pause_id.is_none(), "busy: resume before rebooting");
        self.disconnect()?;
        let until = self.deadline();
        let response = match self.engine()?.boot_usb(rom, until) {
            Ok(line) => line,
            Err(e) => {
                self.fail_backend();
                return Err(e);
            }
        };
        self.boot_mode = match response.as_str() {
            "busy" => bail!("busy: detach the USB/IP client first"),
            "pending" => Boot::Returning,
            mode => Boot::published(mode)?,
        };
        self.pending_end("cancelled");
        self.panel = panel::Panel::new(self.options.image.is_none());
        self.exported = false;
        self.event(
            if self.boot_mode.in_rom() {
                "bootsel"
            } else {
                "power-cycle"
            },
            json!({}),
        );
        if self.boot_mode == Boot::Returning {
            self.event("panel-starting", json!({}));
        } else {
            self.attach_export()?;
            ensure!(
                self.boot_mode.in_rom() == rom,
                "Picoem booted into an unexpected USB mode"
            );
        }
        Ok(())
    }

    // picotool reboot ends the ROM session. Only the importer can drop
    // the old USB attachment. Wait for fresh descriptors before importing.
    pub(super) fn observe_boot(&mut self, row: &Value) -> Result<()> {
        if row["rom_exit"] == true && self.boot_mode.in_rom() {
            self.boot_mode = Boot::Returning;
            self.exported = false;
            self.event("bootloader-reboot", json!({}));
            if !self.external {
                self.disconnect()?;
            }
        } else if let Some(mode) = row["image_usb"].as_str()
            && self.boot_mode == Boot::Returning
        {
            self.boot_mode = Boot::published(mode)?;
            self.attach_export()?;
        }
        Ok(())
    }
}
