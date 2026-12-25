<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Trusted display

**Experimental.** An RS-Key variant for a screen-and-touch RP2350 board (the
reference target is the **Waveshare RP2350-Touch-LCD-2.8**). The screen turns the
key into a *trusted display*: the operations that matter (approving a sign-in,
typing a PIN) happen on the device's own glass, not on the host. A compromised or
phishing host cannot fake what you see or capture what you type. Concretely:

- An **Approve / Deny** prompt paints the *real* relying party for every
  signature. A signature cannot be obtained without a physical tap on a screen
  showing the true `rpId`.
- **PINs are entered on-screen** (a FIDO `clientPIN`/UV, a device PIN, and the
  OpenPGP / PIV PINs over CCID) and never cross USB.
- An on-device browser lets you **inspect and prune** credentials (delete a
  passkey, read the applet state) without a host.

The whole feature is `dep:`-gated. A standard key without a screen compiles
**none** of the UI or driver code (the gate asserts the `rsk-ui` crate is absent
from the default firmware image), so an ordinary build is byte-for-byte
unaffected.

At startup, the backlight stays off until the panel has refreshed with the
full RS-Key logo. The logo stays visible for about 600 ms.

![RS-Key startup screen with the blue logo above the name and “trusted display”](../images/display-splash.png)
![The trusted display's Home screen: a bright "Ready" status beside a check, a status card reading USB connected / Device PIN set / Passkeys 0, and a bottom navigation bar with Home, Passkeys, Apps and Settings tabs](../images/display-home.png)

The panel starts in **Dark**. Tap **Settings → Display → Theme** on the
key to switch to **Light** or back. A short blue line marks the active tab.
The round back button in the upper left returns to the previous screen or
cancels a prompt. When you hold a button, the fill advances from left to
right and the label stays visible.

The screen uses IBM Plex Sans and Mono. Text and icons use four bits of
coverage per pixel. Each icon has its own mask at 14, 16, 18, 20, 36 and 44
pixels. Other sizes scale from the nearest mask. The renderer blends edges
into the surface below using integer arithmetic, even on controls narrower
than their rounded corners.

It uses retained panel writes without a framebuffer or a heap. A full
page is recorded once as compact drawing commands. The firmware compares keyed
128-bit tags for 32×32 visual-state tiles and merges the changed tiles. Typed UI
components can provide smaller exact damage before composition. Idle Home polls
for touch every 16 ms, matching the tabs. Switching tabs keeps the status bar
in place and repaints the area covered by either page and the two navigation
items that changed. Opening a dialog or blanking the panel discards the saved
page bounds. The next tab then takes the full rendering path. Each changed
rectangle uses two 8-row RGB565 buffers while PIO DMA sends the other buffer.
The renderer clips each raster to the band once and writes runs of equal
pixels directly into the buffer. It copies common background rows from
templates in flash.
The buffers use the active stack and do not reduce permanent RAM. RLE checkpoints
and a vertical command index let each band start at its own data. One panel
address window stays open for each rectangle. Small animations still use direct
partial redraws, and there is no antialiasing setting to manage. A scene or SPI
failure stops UI input before an incomplete prompt can stay active.

The display build runs the RP2350 at 160 MHz. A TX-only PIO program emits one
serial bit every two cycles, for an 80 MHz panel clock. A complete 240×320
RGB565 transfer has a 15.36 ms wire-time floor. Both of those numbers are past
what the parts are rated for — the RP2350 is specified to 150 MHz and this
project had recorded 62.5 MHz as the ST7789's write ceiling — so what that costs,
and which of this repo's measurements stop covering this flavor, is written down
in [limitations.md](../limitations.md). A key without a screen sets no clock and
is unaffected.

## Try it without a board

The screens on this page are not photographs — they are what `rsk_ui::render`
draws, at the panel's own 240×320. The same renderer runs in a window:

```sh
cargo run --manifest-path tools/emu/Cargo.toml --target "$HOST" --features raw-sdl -- raw --display
```

That is the whole flow, not a viewer. The ambient loop, the Approve/Deny hold,
the on-screen PIN pad and the Settings menu are the code the board runs
(`crates/rsk-display`); a mouse held on a button enters it through the same
`TouchPad` a finger does, and the power button is the space bar. So the ceremony
this page is about — *a signature cannot be had without a tap on a screen naming
the true relying party* — can be tried before deciding whether to buy the
hardware.

`--taps <file>` replaces the mouse with a script — one contact per line,
`x,y[,hold_ms[,gap_ms]]` in panel pixels, `#` for a comment — so a sequence that
takes six taps to reach can be replayed instead of performed:

```text
# Settings → Security → FIDO PIN
209,301
119,123
119,123
```

The images themselves are regenerated with `rsk-emu raw --screenshots docs/images`
when a screen changes.

To run the compiled firmware itself, build the ordinary display image below,
then launch it with `rsk-emu raw --image target/trustzone/combined.elf --display`.
The window shows pixels captured from the firmware's PIO serial output. Mouse
contacts become CST328 or CST3530 I2C reports; Space drives the board's wake GPIO. Add
`--headless` for scripted runs. In image mode, tap-script hold and gap durations
follow the emulated clock, so a slow host cannot turn a short contact into a
long approval hold. See [display image testing](../testing.md#display-image-testing)
for the runner and its limits.

This exercises firmware instructions, rendering and USB framing against models
of the panel and touch controller. Physical display timing, electrical I2C
behaviour and touch calibration still require the board.

## Building and flashing

Use the package for your board revision. Both use the same ST7789 display,
but their touch controllers have different I²C addresses and register maps.
With the wrong image the screen draws normally and touches do not register.

| Board revision | Touch controller | I²C address | Nix package |
|---|---|---|---|
| V1 | CST328 | `0x1A` | `firmware-display` |
| V2 | CST3530 | `0x58` | `firmware-display-v2` |

Check the board silkscreen or the controller address to identify the revision.
[Waveshare board specifications](https://www.waveshare.com/wiki/RP2350-Touch-LCD-2.8)

```sh
nix build .#firmware-display     # V1 → result/firmware-display.uf2
nix build .#firmware-display-v2  # V2 → result/firmware-display-v2.uf2

# Build V2 from source with the TrustZone builder.
nix develop -c env BOARD=waveshare-touch-lcd DISPLAY_TP_CHIP=cst3530 \
  bash scripts/build.sh --features display
```

The source build writes `target/trustzone/combined.uf2`. Omit
`DISPLAY_TP_CHIP=cst3530` for V1. The board preset selects 16 MiB of flash
and disables the addressable LED, freeing GPIO16 for the backlight.

The board's BAT_PWR button (GPIO25 by default) wakes and sleeps the panel.
Sleeping blanks the screen, locks the on-device UI when a device PIN is set,
and aborts any interrupted host prompt. See [Build options](../build.md) for
`WAKE_PIN` and `WAKE_ACTIVE_HIGH`.

Flash it like any other image (BOOTSEL → `picotool load`, [hardware.md](../hardware.md)).
Two notes:

- The build output is **unsigned**. On a secure-boot device you still
  `picotool seal --sign` it before loading ([signing-keys.md](../signing-keys.md),
  [anti-rollback.md](../anti-rollback.md)). The RP2350 boot ROM verifies the
  signature on boot.
- You can reach BOOTSEL from the panel itself: **Settings → Firmware → reboot to
  BOOTSEL** (a deliberate hold). The reboot routes through the worker so live RAM
  secrets are scrubbed first.

## What's on screen

A bottom **navigation bar** carries four peer tabs, each captioned:

| Tab | What it shows |
|---|---|
| **Home** | USB connection status. Once connected and unlocked, the card shows whether a device PIN is set and how many resident passkeys are stored. The count refreshes when a menu or prompt closes. |
| **Passkeys** | The resident credentials, one row per relying party. |
| **Apps** | Manage PIV and OpenPGP keys or inspect OATH accounts. |
| **Settings** | Display, Security, Firmware, Audit log, Backup, Factory reset. |

### No USB data

If a host hasn’t configured USB within three seconds of USB startup, Home
changes from **Starting...** to **No USB data**. This can happen with a
wall charger or a charge-only cable. Connect the key to a computer or phone
with a USB data cable. Home switches to **Ready** as soon as the host
configures the key.

You can still use the touchscreen and menus while waiting. The usual sleep
and PIN lock timers apply.

![Home with a USB plug and a prompt to use a data cable](../images/display-no-usb.png)

## Approve / Deny — the anti-phishing core

The display names the operation and shows the relying party when the
request includes one. Check the site before you approve.

- A WebAuthn **registration** shows an *Add passkey* card (relying party +
  account, **Cancel / Save**).
- A **sign-in** and the generic OpenPGP / PIV touch prompts share an **approve**
  screen (shield + relying party + a hold-to-approve button). **Deny** refuses
  with `OPERATION_DENIED`.

![The trusted display's sign-in prompt: the trusted title "Sign in?", a globe glyph beside the relying party "github.com" with the account "maxmur" under it, an amber "Approve only if you started this" caution, and a red Deny button beside a blue Hold to approve button](../images/display-approve.png)
![The trusted display's registration prompt: a card titled "Add passkey", showing relying party github.com and account maxmur above Cancel and Save](../images/display-register.png)

Every prompt waits for the previous finger to lift before it will accept a tap,
and a prompt that runs out of time is denied rather than approved — a finger
resting on *Save* when the window expires cancels the registration, it does not
confirm it. The release wait has a floor of its own, so shortening the presence
timeout in the device config cannot shrink it away.

Because the device only knows the relying-party *string* (and its hash), it
shows that string verbatim, never a host-supplied brand logo. A relying-party id
too long for the box is **clipped with a truncation marker**, and the clip keeps
the **registrable-domain suffix** (a leading `…` ellipsis) rather than the head.
So a padded look-alike such as `accounts.google.com.attacker.com` can never hide
its real domain (`…attacker.com`) behind the cut.

![The same sign-in prompt against a padded look-alike relying party: the name is clipped from the front with a leading ellipsis so it reads "…m.attacker.com", leaving the real registrable domain in view rather than the "accounts.google.com" head the attacker padded it with](../images/display-approve-lookalike.png)
 This holds on every screen that
shows an attacker-chosen `rpId`: the permission, approval and enrollment prompts and the
Passkeys manager's list, service-detail title and Confirm-Delete card. A
device-local nickname (which you set, not the host) keeps its head instead.

## Entering a PIN on the trusted screen

![The trusted display's Device PIN screen: a row of masked entry dots and an eye reveal toggle above a 3×4 numeric keypad (1–9, a backspace key, 0, and a blue confirm key), with "8 tries remaining" beneath](../images/display-pin.png)

The panel has an on-screen numeric **PIN pad**: digits are masked, an **eye
toggle** reveals them briefly so you can check before committing, and the minimum
length shows as placeholder dots. Every PIN screen **names which credential it is
collecting** in the header (**Device PIN**, **FIDO PIN**, **PIV PIN** / **PIV
PUK**, or the OpenPGP PINs), so the independent PINs are never confused. The
New / Confirm / current step rides in the caption beneath. The PIN never leaves
the device.

When an app requests a `pinUvAuthToken`, the display explains what the
app will be able to do. It shows the domain for a site-specific permission.
You can choose **Deny** before the key checks the PIN, whether you enter it
on the host or on the display. This returns `OPERATION_DENIED` and costs
no PIN retry (CTAP 2.3 §6.5.5.7).

- **Allow sign-in?** Tap **Allow** for a sign-in request alone (`ga`).
  Check the site and account again on **Sign in?** and hold to approve
  the actual sign-in.
- **Always list passkeys?** Hold to let an app read sites and accounts
  after you reconnect the key. This read-only permission (`pcmr`) lasts
  until a FIDO PIN change or reset. It cannot authorize a sign-in.
- Other permissions and combined requests take a hold. These include
  registration, managing passkeys, changing settings, writing associated
  data and the legacy grant to both create and use passkeys.

![A sign-in permission request for github.com with Deny and Allow](../images/display-sign-in-access.png)
![A persistent request to list sites and accounts with Hold to approve](../images/display-list-access.png)

This backs four things:

- **Built-in user verification.** getInfo advertises `options.uv`. A PIN typed on
  the pad mints a `pinUvAuthToken` via `clientPIN` (`getPinUvAuthTokenUsingUvWithPermissions`),
  checked against the same `EF_PIN` the host `clientPIN` path uses. A platform can
  also skip the token: `makeCredential` / `getAssertion` carrying `options: {uv:
  true}` collect the PIN on the pad directly (CTAP 2.1 §6.1.2 step 11.2), and that
  entry counts as the ceremony's user presence, so the response sets `up` without
  the spec requiring a second gesture. The panel still asks: pad first, then the
  Approve / Deny card, because that card is the only screen naming the relying
  party — the pad carries a trusted, firmware-supplied title and never
  relying-party text.
  With `alwaysUv` on, a request that brings no `pinUvAuthParam` takes the same
  route instead of being refused with `PUAT_REQUIRED`. Declining on the pad ends
  the operation with `OPERATION_DENIED` — deliberately, since the code CTAP would
  have the device send instead (`PUAT_REQUIRED`) asks the host to prompt for the
  same PIN, which would make the refusal meaningless. A wrong PIN still falls back
  to the host path.
- **CCID secure PIN entry (pinpad).** A display build advertises `bPINSupport`
  and handles `PC_to_RDR_Secure`, so GnuPG (OpenPGP PW1/PW3) and OpenSC (PIV PIN)
  collect the PIN on the trusted screen. The PIN never crosses USB in pinpad
  mode. Details and host-driver caveats: [protocol.md §1.3](../protocol.md).
- **U2F under alwaysUv.** A screenless key has to switch CTAP1/U2F off once
  `alwaysUv` is on, since a touch proves no verification. A pad with a PIN set is the
  exception CTAP 2.1 §7.2.4 allows, so U2F keeps working here — each register and
  authenticate names itself on screen (*Register key?* / *Sign in?*) and then collects
  the PIN on the panel. Turning `alwaysUv` on before setting a PIN still disables it;
  there would be nothing to verify against.
- **First boot.** At **Protect device menus?**, choose **Set device PIN**
  or **Continue without PIN**. The key remembers a skip in `EF_DISPLAY`
  until a factory reset. You can set the device PIN later in Settings.

![First boot offers a separate PIN for the device menus](../images/display-onboard.png)

## Passkeys

![The trusted display's Passkeys tab on a device with no resident credentials, showing a key glyph and the empty-state message "No passkeys yet"](../images/display-passkeys.png)

The Passkeys tab lists resident credentials by relying party (real `rpId` +
account count) and drills into a per-account detail where a passkey can be
**deleted** on-device (gated by the device PIN, then a hold), decrypted on the
device, never on the host. The detail's pencil opens a character-wheel **rename**
that sets a short **device-local nickname** for the relying party, shown in place
of its `rpId`. The nickname is sealed at rest (a dedicated `EF_RPNICK` region),
wiped by a reset, and (unlike a host `updateUserInformation`) never re-seals the
credential, so the passkey keeps working. The trade-off: the nickname is
device-local and not seen by host credential managers.

![The trusted display's per-service passkey detail for github.com: a back chevron and a pencil rename affordance beside the title, two account rows (maxmur, and maxmur-work marked UV), and a "2 accounts" footer](../images/display-service.png)

## Apps

![Apps with OpenPGP, PIV and OATH](../images/display-apps.png)

USB power is enough for setup. Open **Apps** and choose an applet. You
can inspect slot details without entering an applet PIN. For changes,
enter the device PIN if you set one, then the credentials of that applet.
Changing the card locally ends the host's PIV and OpenPGP sessions before
its next command.

- **[PIV](piv.md#manage-a-slot-on-the-display)**. Choose 9A, 9C, 9D or 9E.
  For 82–95 open **Retired & F9 → Choose slot**. Each slot shows its
  algorithm, PIN and touch policies, key origin and certificate status.
  You can generate a key, issue a self-signed certificate and export the
  certificate. F9 is read-only.
- **[OpenPGP](openpgp.md#set-up-openpgp-on-the-display)**. Open **Card setup**
  for PINs, recovery, cardholder fields, three-key setup and the public
  certificate. Tap Signature, Encryption or Authentication to see its
  fingerprint and manage that role separately.
- **OATH**. Inspect the label, touch requirement, OTP type, HMAC algorithm,
  digits and TOTP step. The panel doesn't compute codes.

**Export** displays a QR code. Scan each page as text, in order, and
join the pages with a newline between them. The first and last pages of
a locally issued certificate include its armor markers. For an individual
OpenPGP role you get the Base64 public key packet body. Use the complete
certificate to import the identity into GnuPG. Private keys never appear
in these exports.

![The trusted display's OpenPGP overview: Signature (Ed25519), Encryption (X25519), an empty Authentication slot, Card holder and Card setup, with the signature counter and PIN attempts along the bottom](../images/display-openpgp.png)
![The trusted display's PIV overview: Authentication (P-256), Signature (RSA-2048), empty Key Management and Card Auth slots, a "Retired & F9" row showing 2 populated slots, and the PIN / PUK attempt counts](../images/display-piv.png)
![The trusted display's OATH list: three credentials — GitHub:maxmur (TOTP, padlocked for touch), AWS:root (TOTP) and Bank:counter (HOTP) — above the note that codes are shown in the RS-Key app](../images/display-oath.png)

## Settings

![The trusted display's Settings menu with three entries, Display, Security, and Firmware (showing the running bcdDevice build), above the navigation bar](../images/display-settings.png)

![The Display menu with Brightness, Display sleep, Touch timeout and Theme set to Light](../images/display-theme.png)

- **Display** lets you change brightness, display sleep, touch timeout and
  the colour theme. Tap **Theme** to switch between **Dark** and **Light**.
  The change appears immediately. Go back to save it before unplugging the
  key. The next boot uses the saved theme from the splash screen onward.
  New keys and keys upgraded from earlier firmware start in dark mode.
  The key saves brightness, sleep and theme in `EF_DISPLAY`. Touch timeout
  uses `EF_PHY`'s `PresenceTimeout`, the same field that
  `rsk hw --touch-timeout` writes. A configuration lock blocks the host's
  write. You can still change the setting on the panel.
- **Security** lets you set the **device PIN** or open **Device PIN** to
  [change or remove it](#security-model). You can also set or change the
  **FIDO clientPIN** on the panel. Changing the clientPIN asks for the current one
  first, and that prompt *is* the card's `changePIN` check: a **wrong** entry
  spends a retry **and** ends any `pinUvAuthToken` a plugged-in platform holds,
  exactly as a wrong old PIN sent over USB does — the platform just asks for the
  PIN again. Then a **PIV PIN** sub-menu: change the PIV PIN,
  change the PUK, unblock a blocked PIN with the PUK, or **protect the management
  key**. *Protect mgmt key* generates a random AES-256 management key, seals it
  and marks it PIN-protected, the ykman `--protect` scheme, so a host then uses
  the management key with just the PIV PIN (which alone grants management access,
  the panel asks for the device PIN if set, the PIV PIN and a hold). Any
  existing host `PivmanData` (its PIN-change timestamp and other flags) is
  preserved (the obsolete derived-key salt is dropped, exactly as ykman does).
  Last on the page, **Scramble PIN pad** — a toggle, **off by default**. On, the
  ten digit keys are laid out afresh at random for every PIN entry (and again
  between the "New PIN" and "Confirm PIN" steps), so a fingerprint trail, a worn
  patch of glass, or an onlooker who sees your hand but not the panel learns
  nothing from *where* you tapped. It buys nothing against anyone who can see the
  screen — they read the digits off it — and it costs muscle memory: entry is
  slower and mistyping is likelier, against a limit of three wrong PINs per power
  cycle. That trade is the owner's to make, which is why it ships off.
- **Firmware**: the installed `bcdDevice` build and chip serial, the real OTP
  secure-boot fuse state (it warns when secure boot is off rather than claiming a
  check it isn't doing), and the hold-to-**reboot into BOOTSEL** for an over-USB
  update.

![The trusted display's Firmware screen: the installed build number under a chip glyph, "Updates arrive over USB." and an amber warning that updates are NOT verified, the chip serial, and a blue Verify & install button](../images/display-firmware.png)
- **Audit log**: the most recent device-journal events (sign-ins, passkeys
  added, PIN changes, lockouts, resets, power cycles), colour-coded, newest first.

![The trusted display's Audit log: five colour-coded rows newest first — Signed in (now), Passkey added (5m), PIN blocked (1h), PIN changed (2h), Powered on (1d) — with a "5 events" footer](../images/display-audit.png)
- **Backup**. An honest view of the recovery-seed export **window**: whether a
  seed is present and whether its one-time export has been **sealed**. While the
  window is open, **Show recovery** (gated by the device PIN) paints a 24-word
  **BIP-39** phrase or a `T`-of-`N` **SLIP-39** share set **on the trusted
  screen**, derived on the device, never crossing USB, behind a hold + warning,
  wiped the instant they're shown. **Seal backup** closes the window for good
  (until a factory reset). See [seed-backup.md](seed-backup.md).

![The trusted display's Backup screen: an amber "Review needed — Seed export still open." card above rows reading Seed: Present and Backup window: Open, with Show recovery phrase and Seal backup buttons](../images/display-backup.png)
- **Factory reset** clears user data across applets, scrubs flash and reboots
  after the device PIN and a hold. Org attestation, the [PIV F9
  identity](piv.md#attestation) and fused OTP / secure-boot state survive.

A display build is also exempt from the [power-up window](fido2.md#factory-reset)
that makes a screenless key refuse a host `authenticatorReset` more than ten
seconds after it was plugged in. That window exists to stop a wipe being approved
by a press collected under some other pretext; here the panel names the operation,
so a host reset is accepted whenever you confirm it on screen — no replug.

## Security model

![Home shows USB connected, Ready for sign-in, Menus locked and Unlock menus](../images/display-locked.png)

With a device PIN set, the key locks the menus at boot and after inactivity.
Home still shows USB status and hides the passkey count. You can sign in
while the menus are locked. Tap **Unlock menus** and enter the device PIN
to browse the key. A FIDO PIN request during sign-in uses a separate PIN
and retry counter.

To remove the device PIN, open **Settings → Security → Device PIN →
Remove device PIN**. Enter the current device PIN and **Hold to remove**.
This removes the menu lock and the extra device PIN check on backup exports
and administrative commands that use it. It keeps your credentials, FIDO
PIN and FIDO retry count. On the next boot the key skips the setup offer.

![Removal warns that anyone can open menus and that the FIDO PIN stays the same](../images/display-remove-pin.png)

If you forget the device PIN, recovery still requires a host
`authenticatorReset`. This erases credentials. Removing a known device PIN
in Settings preserves them.

This is an experimental variant. Read [threat-model.md](../threat-model.md) and
[limitations.md](../limitations.md) for what the trusted display does and does not
defend against.

## See also

- [Build options](../build.md): the `display` feature and its knobs.
- [Hardware](../hardware.md): boards and flashing.
- [Host protocol §1.3](../protocol.md): CCID pinpad secure PIN entry.
- [FIDO2 / WebAuthn](fido2.md) · [PIV](piv.md) · [OpenPGP](openpgp.md) · [Seed backup](seed-backup.md).
