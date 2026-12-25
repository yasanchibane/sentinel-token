// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Only fixed, data-free views can be identified by a complete pixel match.
use super::*;
use rsk_ui::theme::Theme;
use rsk_ui::{AppsView, ConfirmPrompt, HomeView, Screen, StatusKind, TabView};
use std::sync::OnceLock;

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash, serde::Serialize, serde::Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Tab {
    Home,
    Passkeys,
    Apps,
    Settings,
}

#[derive(Clone, Copy, Debug, Eq, PartialEq, Hash)]
pub enum View {
    Tab(Tab),
    Splash,
    Onboard,
    Save,
    Allow,
    Hold,
}

impl Tab {
    pub fn from_event(row: &Value) -> Option<Self> {
        serde_json::from_value(row.get("tab")?.clone()).ok()
    }

    pub(super) fn identify(bytes: &[u8], theme: Theme) -> Option<Self> {
        [Self::Home, Self::Passkeys, Self::Apps, Self::Settings]
            .into_iter()
            .find(|&tab| View::Tab(tab).pixels(theme) == bytes)
    }
}

impl View {
    pub fn pixels(self, theme: Theme) -> &'static [u8] {
        type Image = OnceLock<Vec<u8>>;
        static PAGES: [[Image; 4]; 2] = [const { [const { Image::new() }; 4] }; 2];
        static SPLASH: [Image; 2] = [const { Image::new() }; 2];
        static ONBOARD: [Image; 2] = [const { Image::new() }; 2];
        static SAVE: [Image; 2] = [const { Image::new() }; 2];
        static ALLOW: [Image; 2] = [const { Image::new() }; 2];
        static HOLD: [Image; 2] = [const { Image::new() }; 2];
        let i = usize::from(theme == Theme::Light);
        let cache = match self {
            Self::Tab(tab) => &PAGES[i][tab as usize],
            Self::Splash => &SPLASH[i],
            Self::Onboard => &ONBOARD[i],
            Self::Save => &SAVE[i],
            Self::Allow => &ALLOW[i],
            Self::Hold => &HOLD[i],
        };
        cache.get_or_init(|| theme.with(|| self.draw()))
    }

    fn draw(self) -> Vec<u8> {
        let mut lcd = crate::display::Panel::new();
        match self {
            Self::Tab(tab) => {
                let home = HomeView {
                    status: StatusKind::Idle,
                    pin_set: false,
                    passkeys: 0,
                };
                let apps = AppsView::default();
                let page = match tab {
                    Tab::Home => TabView::Home(&home),
                    Tab::Passkeys => TabView::Passkeys {
                        rows: &[],
                        page: 0,
                        total: 0,
                    },
                    Tab::Apps => TabView::Apps(&apps),
                    Tab::Settings => TabView::Settings {
                        version: crate::bcd::BCD_DEVICE,
                    },
                };
                page.present(&mut lcd, None);
            }
            Self::Splash | Self::Onboard => {
                let screen = if self == Self::Splash {
                    Screen::Splash
                } else {
                    Screen::Onboard
                };
                let _ = rsk_ui::render(&mut lcd, &screen);
            }
            Self::Save | Self::Allow | Self::Hold => {
                let prompt = ConfirmPrompt::new("Confirm request", b"Details hidden", &[]);
                let _ = if self == Self::Save {
                    rsk_ui::render_add_passkey(&mut lcd, &prompt.primary, &prompt.secondary)
                } else if self == Self::Allow {
                    rsk_ui::render_permission(&mut lcd, &prompt, &[], true)
                } else {
                    rsk_ui::render(&mut lcd, &Screen::Confirm(prompt))
                };
            }
        }
        lcd.pixels()
            .into_iter()
            .flat_map(u16::to_be_bytes)
            .collect()
    }
}
