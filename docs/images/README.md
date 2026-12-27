<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# docs/images

Illustrations for the documentation. Referenced from the `docs/*.md` pages with
**relative** paths (`![…](images/foo.svg)`) so they render both on GitHub and in
the mdBook site.

- Prefer **SVG** for diagrams (crisp, tiny, no theme baked in), **PNG** for
  screenshots, **GIF/APNG** for motion. Keep binaries small: the versioned site
  duplicates `docs/` per build.
- Diagrams are hand-authored unless the Source column says **generated**.
  Follow the [brand book](https://rskey.dev/brand/#identity) and its
  [color tokens](https://rskey.dev/brand/tokens.css) in both themes.
  Copy the `#arcs` path at its original stroke width. Use `--action` for the
  arcs, `--blue` for emphasis, `--line` for dividers and `--edge` for borders.
  Match the landing page wires with 48% blue mixed into `--edge-hover`.
  Preserve the device LED colors and terminal output in both themes.
- Keep each SVG self-contained with `prefers-color-scheme`. Set titles in
  Geist at 22 px and weight 550. Use Geist Mono for commands and addresses.
  The book build embeds the fonts in its copies. Check the fallbacks on
  GitHub too. Use a 20 px dot grid for flows and plain backgrounds for tables.
- Leave about 6 SVG units of clear space between each connector and the node
  border. Measure from the painted edge of the arrowhead, including its stroke.
  Check both ends of a two-way arrow at phone width. Keep branch points joined.
- Third-party screenshots (browser dialogs, `ykman`, GnuPG, ...) keep their
  origin noted here.

| File | What | Source |
|---|---|---|
| `rp2350-one.webp`, `boards/` | RP2350-One, Token2 Pico and Waveshare Touch LCD renders, WebGL viewer and textures | [RS-Key landing](https://github.com/RS-Key/landing/tree/c66d811/design), AGPL-3.0-only. Copy the gzip-compressed `.mesh` exports as `.mesh.gz`. |
| `one-controls.svg` | BOOT, RESET and LED on the RP2350-One | Embedded `rp2350-one.webp` with control labels |
| `picoforge-overview-{light,dark}.webp` | Device Overview with sample data, from [the landing page](https://github.com/RS-Key/landing) | [PicoForge](https://github.com/librekeys/picoforge/tree/92f9eab7e396071f7865e92e7b0302c1eaa2d91d) © 2026 Suyog Tandel and PicoForge contributors, [AGPL-3.0](https://github.com/librekeys/picoforge/blob/92f9eab7e396071f7865e92e7b0302c1eaa2d91d/LICENSE) |
| `usb-request.svg` | USB controller, framing and applet dispatch | [Architecture](../architecture.md) |
| `firmware-build.svg` | Combined ELF, UF2 and Secure Boot signing | [Build](../build.md) |
| `seed-export.svg` | Host export, PIN checks and finalization | [Threat model](../threat-model.md) |
| `audit-window.svg` | Eviction from the journal and the chain head | [Audit](../guides/audit.md) |
| `fleet-identity.svg` | Challenge, signature and enrollment record | [Fleet](../guides/fleet.md) |
| [`emulator/focus-{button,screen}-{light,dark}.webp`](https://github.com/RS-Key/rsk-emu/tree/main/docs/images/emulator) | Button and touchscreen prompts in Focus | [Landing page](https://github.com/RS-Key/landing/tree/c66d811/public/assets), `emulator-{button,screen}-{light,dark}.webp` |
| `what-it-is.svg` | Original firmware overview linked from the changelog | RS-Key |
| `flash-map.svg` | RP2350-One 4 MB flash address map | original — from `firmware/memory.x` / `flash_storage.rs` |
| `flash-map-sizes.svg` | 4 MB vs 16 MB layout (how `FLASH_SIZE` scales it) | original — from `firmware/build.rs` |
| `ctaphid-frame.svg` | CTAPHID 64-byte init + continuation frame layout | original — from `protocol.md` §1.2 / [`rsk/ctaphid.py`](https://github.com/RS-Key/rsk-cli/blob/main/rsk/ctaphid.py) |
| `apdu-cases.svg` | ISO-7816 short-APDU cases 1–4 (header, Lc, data, Le) | original — from `protocol.md` §1.1 / [`rsk/ccid.py`](https://github.com/RS-Key/rsk-cli/blob/main/rsk/ccid.py) |
| `phy-record.svg` | EF_PHY TLV record + a worked three-record example | original — from `crates/rsk-phy/src/lib.rs` |
| `cred-box.svg` | FIDO credential box + 42-byte resident id byte layout | original — from `crates/rsk-fido/src/credential.rs` |
| `boot-flow.svg` | Boot sequence: bootrom → provision (pre-attach) → serve | original — from `firmware/src/main.rs` |
| `crate-graph.svg` | Crate dependency layers | The book generates this diagram from the workspace manifests with `scripts/checks/crate_graph.py`. |
| `otp-fuse-map.svg` | OTP rows RS-Key provisions, by page + write path | original — from [`rsk/otp.py`](https://github.com/RS-Key/rsk-cli/blob/main/rsk/otp.py) / `secureboot.py` |
| `secure-boot-chain.svg` | Host sign → BOOTSEL flash → bootrom verify chain | original — from `production.md` / `picotool seal` |
| `rollback-timeline.svg` | 48-bit rollback thermometer + boot decision | original — from `anti-rollback.md` |
| `led-status.svg` | Status-LED cheat sheet (state → colour/effect), SMIL-animated | original — from `guides/led.md` |
| `tui-cockpit.svg` | rsk-tui cockpit terminal mockup (Overview section) | original — modeled on the running cockpit ([rsk-tui](https://github.com/RS-Key/rsk-tui)), serial redacted |
| `threat-tiers.svg` | Defense tiers vs out-of-scope (what RS-Key defends) | original — from `threat-model.md` |
| `soft-lock-states.svg` | Soft-lock state machine (Sealed / Locked / Unlocked) | original — from `guides/soft-lock.md` |
| `seed-backup-window.svg` | Seed-export one-time window (No seed / Open / Finalized) | original — from `guides/seed-backup.md` |
| `backup-key-redundancy.svg` | Primary + backup key enrolled at each account | original — from `guides/backup-key.md` |
| `display-home.png` | Trusted display — Home / "Ready" screen | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-pin.png` | Trusted display — Device PIN pad | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-passkeys.png` | Trusted display — Passkeys (empty) | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-apps.png` | Trusted display — Apps browser | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-settings.png` | Trusted display — Settings menu | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-theme.png` | Trusted display — Display settings and current theme | original — rendered by `rsk_ui::render` at 240×320 (`rsk-emu raw --screenshots`) |
| `display-locked.png` | Trusted display — Locked screen | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-approve.png` | Trusted display — Sign-in Approve / Deny prompt | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-approve-lookalike.png` | Trusted display — Approve prompt, padded look-alike rpId clipped to its registrable domain | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-register.png` | Trusted display — "Save new passkey?" enrollment prompt | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-service.png` | Trusted display — Passkeys — per-service detail (accounts, rename) | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-openpgp.png` | Trusted display — Apps — OpenPGP overview | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-piv.png` | Trusted display — Apps — PIV overview | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-oath.png` | Trusted display — Apps — OATH credential list | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-firmware.png` | Trusted display — Settings — Firmware (build, serial, secure-boot state) | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-audit.png` | Trusted display — Settings — Audit log | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-backup.png` | Trusted display — Settings — Backup / seed-export window | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |

## Display themes

The display guide uses paired 240 × 320 PNGs. Keep the dark files here
and the light files under `light/` with the same names. Both sets use
[the emulator fixtures](https://github.com/RS-Key/rsk-emu/blob/main/src/shots.rs).
Render `shoot` once under
`Theme::Dark.with` and once under `Theme::Light.with`, using
`Theme::current()` for both Settings fixtures instead of their fixed
themes. The unmodified `--screenshots` command produces mixed themes.

## Emulator illustrations

See the [capture instructions and sources](https://github.com/RS-Key/rsk-emu/blob/main/docs/images/README.md)
for the emulator screenshots and diagrams.
