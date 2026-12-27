// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! One optional color slot. Host data cannot change text, layout or the active theme.

#![deny(
    clippy::indexing_slicing,
    clippy::unwrap_used,
    clippy::expect_used,
    clippy::panic,
    clippy::cast_possible_truncation
)]

pub const EF_THEME: u16 = 0xE031;
pub const LEN: usize = 16;
const VERSION: u8 = 1;
pub type Colors = [[u8; 3]; 5];

pub fn decode(block: &[u8]) -> Option<Colors> {
    let (&VERSION, bytes) = block.split_first()? else {
        return None;
    };
    let (colors, tail) = bytes.as_chunks::<3>();
    let colors: Colors = colors.try_into().ok()?;
    let [bg, surface, key, text, accent] = colors;
    // Keep dark surfaces and readable labels even for a host bypassing the CLI.
    if !tail.is_empty()
        || [bg, surface, key].into_iter().flatten().any(|c| c > 63)
        || text.into_iter().any(|c| c < 176)
    {
        return None;
    }
    let [r, g, b] = accent.map(u16::from);
    (r <= g.max(b) && 3 * r + 6 * g + b >= 1660).then_some(colors)
}

pub fn load<S: rsk_fs::Storage>(
    fs: &mut rsk_fs::Fs<S>,
) -> Result<Option<[u8; LEN]>, rsk_sdk::error::Error> {
    let mut block = [0; LEN + 1];
    let Some(n) = fs.try_read(EF_THEME, &mut block)? else {
        return Ok(None);
    };
    let bytes = block.get(..n).ok_or(rsk_sdk::error::Error::WrongLength)?;
    bytes
        .try_into()
        .map(Some)
        .map_err(|_| rsk_sdk::error::Error::WrongLength)
}
