<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Trusted display

On the Waveshare RP2350-Touch-LCD-2.8, you can check a sign-in request,
enter a PIN and manage passkeys on the key itself. The display build is
experimental. [Check your board revision](#building-and-flashing)
before installing it.

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/boards/touch-lcd-approve.webp">
    <img src="../images/boards/touch-lcd-approve-light.webp" width="260" alt="The touchscreen asks you to approve a sign-in to github.com">
  </picture>
</p>

To try the same controls without a board, select the touchscreen in the
[WebAuthn Playground](https://demo.rskey.dev/). Use a test account.
Have a display UF2? [Boot it in a browser](../emulator/web.md).
For your own application, [connect a desktop key](../emulator/overview.md).

<span id="whats-on-screen"></span>

## First use

When **Protect device menus?** appears, choose **Set device PIN** to lock
the menus. **Continue without PIN** skips this step. The key remembers
your choice until a factory reset. You can set a device
PIN later under **Settings → Security**.

The **FIDO PIN** is separate. To set it before your first sign-in,
open **Settings → Security → Set FIDO PIN**. Each PIN has its own retry
counter.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-onboard.png">
    <img src="../images/light/display-onboard.png" width="240" height="320" loading="lazy" alt="First boot offers Set device PIN or Continue without PIN.">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-home.png">
    <img src="../images/light/display-home.png" width="240" height="320" loading="lazy" alt="Home shows Ready, USB connected, Device PIN set and no passkeys.">
  </picture>
</p>

Use the tabs along the bottom to switch between **Home**, **Passkeys**,
**Apps** and **Settings**. A blue line marks the active tab. The back
button in the upper left returns to the previous screen or cancels
a prompt. When you hold a button, wait for the bar to fill.

**Home** shows how many resident passkeys the key holds and whether a
device PIN is set. Both values refresh when the host finishes a change.
You can leave the Home tab open while registering a passkey.

<span id="approve--deny--the-anti-phishing-core"></span>

## Save a passkey and sign in

1. Start a registration in your browser. On **Add passkey**, check the
   site and account. Tap **Save** to register or **Cancel** to stop.
2. Start a sign-in. If the key asks **Allow sign-in?**, tap **Allow**
   to let the app request a signature. You still approve the sign-in
   separately.
3. On **Sign in?**, check the domain again. Hold the blue button to
   approve. If you didn't start the request, tap **Deny**.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-register.png">
    <img src="../images/light/display-register.png" width="240" height="320" loading="lazy" alt="Add passkey shows the site and account above Cancel and Save.">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-approve.png">
    <img src="../images/light/display-approve.png" width="240" height="320" loading="lazy" alt="Sign in to github.com as maxmur, with Deny and Hold to approve.">
  </picture>
</p>

Each prompt waits for you to lift your finger from the previous screen.
If the timer expires during a hold, the key cancels the request. The
release wait has a minimum duration even if you shorten the touch timeout.
OpenPGP and PIV use the same approval controls when they require a touch.

### Check the end of the domain

The key displays the relying party ID (`rpId`) supplied in the request.
It cannot see the browser's address bar. Compare the two before you approve.

A long name loses characters at the **left**. For example,
`accounts.google.com.attacker.com` ends in `attacker.com`. The leading
ellipsis tells you that part of the name is hidden.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-approve-lookalike.png">
    <img src="../images/light/display-approve-lookalike.png" width="240" height="320" loading="lazy" alt="The clipped site name ends in attacker.com.">
  </picture>
</p>

This applies to permissions, registrations, approvals and deletion prompts,
as well as the Passkeys list and service details. A nickname you choose
on the device keeps its beginning instead.

The default firmware can answer [silent requests](fido2.md#touch-and-silent-assertions)
without an approval screen. See [security limits](#security-model) before
using the key with a host you don't trust.

## Entering a PIN on the trusted screen

Read the title before entering digits. It identifies the device PIN,
FIDO PIN, PIV PIN, PIV PUK or OpenPGP PIN. The caption tells you whether
to enter your current PIN, choose a new one or confirm it. Empty dots
indicate the minimum length. Tap the eye to check the digits briefly.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-pin.png">
    <img src="../images/light/display-pin.png" width="240" height="320" loading="lazy" alt="Device PIN keypad with masked digits, a reveal control and the remaining attempts.">
  </picture>
</p>

A PIN entered on the panel stays on the key. A browser or smart-card
client can also ask for a PIN on the computer. That input is visible
to the host. See [PIN protocols](#pin-protocols) for the conditions
that select each path.

### App permissions

Before checking a PIN for a `pinUvAuthToken`, the key explains what the
app can do and names the site for site-specific requests. Tap **Deny**
to refuse without spending a PIN retry. The key returns `OPERATION_DENIED`
whether the PIN would have been entered on the host or on the display
(CTAP 2.3 §6.5.5.7).

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-sign-in-access.png">
    <img src="../images/light/display-sign-in-access.png" width="240" height="320" loading="lazy" alt="Allow sign-in grants permission to request a sign-in for github.com.">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-list-access.png">
    <img src="../images/light/display-list-access.png" width="240" height="320" loading="lazy" alt="Always list passkeys allows an app to read sites and accounts after reconnecting.">
  </picture>
</p>

- **Allow sign-in?** A tap grants sign-in permission alone (`ga`).
- **Always list passkeys?** A hold allows read-only access to sites and
  accounts (`pcmr`), even after reconnecting. It expires on a FIDO PIN
  change or reset. It cannot authorize a sign-in.
- Other permissions require a hold. These include registration, managing
  credentials, changing settings, writing associated data and the legacy
  combined permission to create and use passkeys.

## Passkeys

Select a site to see its resident credentials. Tap the pencil to give
the site a local nickname with the character wheel. To delete a passkey,
select the account, enter the device PIN if set and hold to confirm.
Check that you have another way to sign in before deleting it.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-passkeys.png">
    <img src="../images/light/display-passkeys.png" width="240" height="320" loading="lazy" alt="An empty Passkeys tab.">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-service.png">
    <img src="../images/light/display-service.png" width="240" height="320" loading="lazy" alt="Two accounts for github.com and the pencil control for renaming the site.">
  </picture>
</p>

The device decrypts the records locally. Nicknames live in a separate
sealed region (`EF_RPNICK`). Renaming a site leaves the credential
unchanged and doesn't rename it in a host credential manager.
A reset clears the nicknames.

## Apps

USB power is enough to open **Apps** and inspect slot details. To make
changes, enter the device PIN if set, then the applet's credentials.
A local card change ends the host's PIV and OpenPGP sessions before
its next command.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-apps.png">
    <img src="../images/light/display-apps.png" width="240" height="320" loading="lazy" alt="Apps lists OpenPGP, PIV and OATH.">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-openpgp.png">
    <img src="../images/light/display-openpgp.png" width="240" height="320" loading="lazy" alt="OpenPGP shows the three key roles, cardholder and PIN attempts.">
  </picture>
</p>

- **[OpenPGP](openpgp.md#set-up-openpgp-on-the-display)**. Open **Card setup**
  for PINs, recovery, cardholder fields, three-key setup and the public
  certificate. Tap Signature, Encryption or Authentication to inspect a
  fingerprint or manage that role.
- **[PIV](piv.md#manage-a-slot-on-the-display)**. Choose 9A, 9C, 9D or 9E.
  For 82–95 open **Retired & F9 → Choose slot**. Each slot shows its
  algorithm, PIN and touch policies, key origin and certificate status.
  You can generate a key, issue a self-signed certificate and export the
  certificate. F9 is read-only.
- **[OATH](oath.md)**. Inspect labels, touch requirements, OTP type, HMAC
  algorithm, digit count and TOTP step. The panel doesn't compute codes.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-piv.png">
    <img src="../images/light/display-piv.png" width="240" height="320" loading="lazy" alt="PIV slots, retired keys and remaining PIN and PUK attempts.">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-oath.png">
    <img src="../images/light/display-oath.png" width="240" height="320" loading="lazy" alt="OATH lists two TOTP accounts and one HOTP account.">
  </picture>
</p>

**Export** shows a QR code. Scan each page as text in order and join the
pages with a newline between them. The first and last pages of a locally
issued certificate include its armor markers. An individual OpenPGP role
exports the Base64 public key packet body. Use the complete certificate
to import the identity into GnuPG. Private keys stay on the device.

## Settings

### Display

Open **Settings → Display → Theme** to choose a palette. **RS-Key Dark**
and **RS-Key Light** come first. A fresh key uses **RS-Key Dark**.
The dots beside each name show its colors. Use the arrows below the list
to browse without changing the display.

Tap a row to apply the theme. A checkmark moves to your selection.
The key saves it automatically and opens the same page next time.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-settings.png">
    <img src="../images/light/display-settings.png" width="240" height="320" loading="lazy" alt="Settings opens Display, Security and Firmware.">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-theme.png">
    <img src="../images/light/display-theme.png" width="240" height="320" loading="lazy" alt="Display settings show brightness, sleep, touch timeout and theme.">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-theme-picker.png">
    <img src="../images/light/display-theme-picker.png" width="240" height="320" loading="lazy" alt="The first page of themes shows five color samples and a checkmark beside the current theme.">
  </picture>
</p>

The key saves brightness, sleep, theme and the first-boot choice in
`EF_DISPLAY`. Touch timeout
uses `PresenceTimeout` in `EF_PHY`, the same field as `rsk hw --touch-timeout`.
A configuration lock blocks host changes. You can still change it on the panel.

#### Upload a custom theme

Use `rsk` 0.3.64 or later with display firmware from 0.5.2. Save the output
of `rsk theme example` as `theme.json` and edit the five colors. The first
command checks the file offline. For the other two, connect one display key.

```sh
rsk theme upload theme.json --check
rsk theme upload theme.json
rsk theme show
```

Enter the FIDO PIN in the terminal if prompted. Enter the device PIN on
the screen if set, then confirm **Save custom theme?** on the key.
The CLI checks the stored colors against the file. Reconnect the key,
open **Settings → Display → Theme** and tap **Custom** on the second page.
If **Custom** was already active, the new colors appear at the next boot.
The built-in palettes remain available.

Each upload replaces the one custom slot. To keep a copy first, save
the JSON from `rsk theme show`. An empty slot returns `null`.
Use dark backgrounds, bright text and a bright accent. The
[color limits](../protocol.md#custom-display-palette) keep the labels
readable. Warning and destructive actions keep their firmware colors.

### Security

Open **Device PIN** to [change or remove the menu lock](#security-model).
Changing the FIDO PIN requires the current FIDO PIN. A wrong entry spends
a retry and invalidates the connected host's `pinUvAuthToken`.

Under **PIV PIN** you can change the PIN or PUK and unblock a PIN with
the PUK. **Protect mgmt key** generates and seals a random AES-256
management key. The panel asks for the device PIN if set, the PIV PIN
and a hold. Afterward the PIV PIN alone grants management access from
the host. This matches `ykman --protect` and preserves `PivmanData` flags
and the PIN-change timestamp while dropping the derived-key salt.

**Scramble PIN pad** randomizes the digits for each entry, including
between choosing and confirming a PIN. This makes tap positions and
fingerprints harder to interpret. Anyone watching the screen can still
read the digits. The setting defaults to off. Take care when entering
a FIDO PIN on a shuffled keypad. Three mistakes block further attempts
until you disconnect power.

### Firmware and audit log

**Firmware** shows the installed build (`bcdDevice`), chip serial and
Secure Boot fuse state. Hold **Verify & install** to reboot into BOOTSEL
for a USB update. The worker scrubs live secrets first. If Secure Boot
is off, the boot ROM does not enforce signature verification.

**Audit log** lists the newest events first, including sign-ins, new
passkeys, denials, PIN changes, lockouts, resets and power cycles.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-firmware.png">
    <img src="../images/light/display-firmware.png" width="240" height="320" loading="lazy" alt="Firmware shows the build, serial number and a warning that Secure Boot is off.">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-audit.png">
    <img src="../images/light/display-audit.png" width="240" height="320" loading="lazy" alt="Recent events in the audit log, newest first.">
  </picture>
</p>

### Backup and reset

**Backup** shows whether a seed exists and whether export is open. To
view recovery words, set a device PIN first. Choose **Show recovery phrase**,
enter the PIN and follow the hold prompt in private. The key displays
24 BIP-39 words or a threshold set of SLIP-39 shares locally. The words
never cross USB in this flow. The firmware clears the temporary secret
buffers after rendering.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-backup.png">
    <img src="../images/light/display-backup.png" width="240" height="320" loading="lazy" alt="Backup shows a seed with an open export window.">
  </picture>
</p>

**Seal backup** closes the export window. You cannot reopen it through
the normal interface. A factory reset creates a different seed. Read
[seed backup](seed-backup.md) before sealing.

**Factory reset** on the panel clears user data across applets, scrubs
flash and reboots after the device PIN check and a hold. Organization
attestation, the [PIV F9 identity](piv.md#attestation) and fused OTP
and Secure Boot settings survive.

## Security model

With a device PIN set, menus lock at boot, after inactivity and when the
screen sleeps. Home still shows USB status and hides the passkey count.
You can sign in while the menus are locked. Tap **Unlock menus** and enter
the device PIN to browse the key.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-locked.png">
    <img src="../images/light/display-locked.png" width="240" height="320" loading="lazy" alt="Home allows sign-in while the menus are locked.">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-remove-pin.png">
    <img src="../images/light/display-remove-pin.png" width="240" height="320" loading="lazy" alt="Removing the device PIN unlocks the menus and leaves the FIDO PIN in place.">
  </picture>
</p>

To remove the lock, open **Settings → Security → Device PIN → Remove device PIN**.
Enter the current device PIN and **Hold to remove**. This removes the
extra check on backup exports and administrative commands that use it.
Credentials, the FIDO PIN and its retry count stay intact. The next boot
skips the setup offer.

If you forget the device PIN, a host [FIDO reset](fido2.md#factory-reset)
(`authenticatorReset`) clears it and erases your FIDO credentials.
A display key names the reset on screen and requires confirmation.
You can confirm it at any time. A screenless key accepts this request
only within ten seconds of connecting.

The display shows the operation the firmware received. It cannot establish
that the request came from the browser tab you intended. See the
[threat model](../threat-model.md) and [limitations](../limitations.md).

## No USB data

Home changes from **Starting...** to **No USB data** if the host hasn't
configured USB within three seconds. Connect to a computer or phone with
a USB data cable. **Ready** appears once the host configures the key.
Menus and the usual sleep and PIN lock timers work on USB power alone.
When unlocked and connected, Home refreshes the passkey count after
a menu or prompt closes.

<p class="panels">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-splash.png">
    <img src="../images/light/display-splash.png" width="240" height="320" loading="lazy" alt="RS-Key startup logo.">
  </picture>
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="../images/display-no-usb.png">
    <img src="../images/light/display-no-usb.png" width="240" height="320" loading="lazy" alt="Home asks for a data cable when the key has power but no USB connection.">
  </picture>
</p>

The **BAT_PWR** button (GPIO25 by default) wakes or sleeps the panel.
Sleep cancels any active host prompt. See [build options](../build.md)
for `WAKE_PIN` and `WAKE_ACTIVE_HIGH`.

## Building and flashing

Use this section for the **Waveshare RP2350-Touch-LCD-2.8**. A button
board needs [different firmware](../hardware.md). To test a display
file before loading it onto hardware, [run it in a tab](../emulator/web.md).

Check the revision printed on your board. The `display` release is
for V1. For V2, build `firmware-display-v2`. Both boards
have an ST7789 display. The controllers use different I²C addresses and
register maps. If the screen lights up but ignores taps, check the image.

If the marking is unclear, check the I²C address. The V1 controller
(CST328) uses `0x1A`. The V2 controller (CST3530) uses `0x58`.
See [Waveshare specifications](https://www.waveshare.com/wiki/RP2350-Touch-LCD-2.8).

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

Local builds are unsigned. On a key with Secure Boot enabled,
[sign the combined image](../signing-keys.md) before loading it and
check the [anti-rollback policy](../anti-rollback.md).

Use the [manual installation steps](../quickstart.md#install-manually).
After the board restarts, check that it responds to a tap, then
[set up the screen](#first-use) and [try a sign-in](#save-a-passkey-and-sign-in).

## Try it without a board

Open the [Playground](https://demo.rskey.dev/) for a ready-to-use
virtual touchscreen. To test your own build, [load a display UF2](../emulator/web.md)
or [use Picoem](../emulator/backends.md) with a local USB client.

To try local changes to the display code, open a terminal in
[RS-Key](https://github.com/RS-Key/RS-Key). The [build script](../testing.md#test-a-local-firmware-checkout)
compiles the emulator with SDL support and your firmware crates.

```sh
nix develop
host=$(rustc --print host-tuple)
python3 scripts/emu-cargo.py build --locked --target "$host" --features raw-sdl
emu="target/emu/$host/debug/rsk-emu"
"$emu" raw --display
```

Click or hold the mouse to touch the panel. Space acts as the power button.
The window uses the same `crates/rsk-display` flows and `TouchPad` input
as the board. The screenshots in this guide come from the firmware renderer
at the panel's native 240 × 320 resolution.

<details>
<summary>Replay taps or run the compiled firmware</summary>

Pass `--taps <file>` to replace the mouse with a script. Each line is
`x,y[,hold_ms[,gap_ms]]` in panel pixels. Lines starting with `#` are
comments. This sequence opens the FIDO PIN setting.

```text
# Settings → Security → FIDO PIN
209,301
119,123
119,123
```

To test the compiled image, build the display ELF above and run
`"$emu" raw --image target/trustzone/combined.elf --display` in the same shell.
The window shows pixels from the firmware's PIO serial output. Mouse
contacts become CST328 or CST3530 I²C reports. Space drives the wake GPIO.
Add `--headless` for scripted runs. The emulated clock measures holds
and gaps, so a slow host won't turn a tap into a long approval hold.

[Image testing](../testing.md#display-image-testing) exercises firmware
instructions, rendering and USB framing. Display timing, electrical I²C
behavior and touch calibration still require hardware.

</details>

## PIN protocols

<details>
<summary>FIDO verification, U2F and CCID pinpad support</summary>

**Built-in verification.** The key advertises `options.uv` in `getInfo`.
With `getPinUvAuthTokenUsingUvWithPermissions`, entering a PIN on the
panel issues a `pinUvAuthToken`. The key checks the same `EF_PIN` as
the host `clientPIN` path.

A platform can skip the token and request `options: {uv: true}` in
`makeCredential` or `getAssertion`. Entering the PIN on the pad counts
as presence (`up`, CTAP 2.1 §6.1.2 step 11.2). The key still shows an
approval prompt because the PIN pad has a firmware-supplied title and
no site name.

With `alwaysUv`, a request without `pinUvAuthParam` follows the same path.
Declining returns `OPERATION_DENIED`. Returning `PUAT_REQUIRED` would ask
the host to prompt for the same PIN again. A wrong PIN still falls back
to the host path.

**U2F with `alwaysUv`.** CTAP 2.1 §7.2.4 allows a key with a display
and a configured FIDO PIN to keep U2F enabled. The key shows **Register key?**
or **Sign in?**, then collects the PIN. A key without a screen or without
a configured PIN disables U2F when `alwaysUv` is enabled.

**CCID pinpad.** The display build advertises `bPINSupport` and handles
`PC_to_RDR_Secure`. GnuPG can collect OpenPGP PW1/PW3 and OpenSC can
collect the PIV PIN on the screen. In pinpad mode the PIN never crosses
USB. See [host protocol §1.3](../protocol.md) for driver requirements.

</details>

## Display implementation

<details>
<summary>Rendering, memory use and panel timing</summary>

Screenless builds omit the UI and drivers. The build checks that
`rsk-ui` is absent from the default image. At startup the backlight stays
off until the panel has refreshed with the full logo, which stays visible
for about 600 ms.

The renderer uses IBM Plex Sans and Mono. Text and icons use four bits
of coverage per pixel. Icons have masks at 14, 16, 18, 20, 36 and 44 pixels.
Other sizes scale from the nearest mask. Integer arithmetic blends edges
into the surface even on controls narrower than their rounded corners.

The renderer records a page once as compact drawing commands. It uses
retained panel writes without a framebuffer or heap. The firmware compares keyed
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

The display build runs the RP2350 at 160 MHz. A TX-only PIO program emits
one serial bit every two cycles for an 80 MHz panel clock. A 240 × 320
RGB565 transfer takes at least 15.36 ms on the wire. The RP2350 is rated
for 150 MHz and the project recorded a 62.5 MHz ST7789 write ceiling.
Both clocks exceed those limits. See [limitations](../limitations.md)
for measurement coverage. Screenless builds leave the clock unchanged.

</details>

<span id="see-also"></span>

[Hardware](../hardware.md) · [Build options](../build.md) · [FIDO2](fido2.md) · [PIV](piv.md) · [OpenPGP](openpgp.md) · [Seed backup](seed-backup.md)
