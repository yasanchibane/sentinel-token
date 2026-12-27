<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Quick start

Install RS-Key on a fresh board and sign in with a test passkey.
Allow about ten minutes. You need a USB data connection and the
[firmware for your board](hardware.md#tested-boards).

> **Use a test account.** RS-Key is experimental and has had no independent
> security audit. The chip has no dedicated secure element. Check the
> [threat model](threat-model.md) before using real credentials.

<span id="what-you-need"></span>

No board yet? Open the [WebAuthn Playground](https://demo.rskey.dev/),
select the virtual touchscreen and [try the sign-in](#sign-in).
To test a local application, use the [desktop emulator](https://docs.rskey.dev/emulator/overview.html).

<span id="0-easy-way-use-the-web-flasher"></span>

## Install the firmware

In desktop Chrome or Edge, open the [web flasher](https://flash.rskey.dev/).
Select the image for your board. Hold **BOOT** (sometimes labeled **BOOTSEL**)
while you plug it in, then release the button. Follow the prompts to verify
and flash the image. When the board restarts, [set a PIN](#set-a-pin).

![On the RP2350-One, BOOT is beside the flash chip on the left, RESET is on the right, and the status LED is near the USB contacts.](images/one-controls.svg)

You can leave Secure Boot and OTP provisioning for later. **Writing OTP
fuses is permanent.** If the key already has Secure Boot enabled, follow
[production setup](production.md) and use a signed update that preserves
the flash layout.

<span id="1-get-the-firmware"></span>
<span id="2-flash"></span>

### Install manually

1. Download the matching UF2 from [Releases](https://github.com/RS-Key/RS-Key/releases/latest).
   For the Waveshare RP2350-One, choose `rs-key-<tag>-default.uf2`.
   [Verify the download](supply-chain.md#verifying-a-download) before copying it.
2. Hold **BOOT** while plugging in the board. If it's already connected,
   hold **BOOT** and tap **RESET**. Release **BOOT** when you see the
   `RP2350` drive.
3. Copy the UF2 to that drive. It disappears when the board restarts.
   Look for `RS-Key Security Key` in the USB device list.

<details>
<summary>Install from a terminal or build from source</summary>

Use your UF2 filename in place of `firmware.uf2`. On macOS, run
`cp firmware.uf2 /Volumes/RP2350/`. On Linux, use the mounted drive's path.
To verify the write and bypass the emulated FAT drive, run

```sh
picotool load -v firmware.uf2 && picotool reboot
```

For a release, the [RS-Key CLI](guides/cli.md) can verify the signature,
checksum and, with GitHub CLI installed, build provenance before it calls
`picotool`. Save `SHA256SUMS` and `SHA256SUMS.sigstore.json` beside the
UF2 from the same release. Keep the original filename and substitute
the release tag in
`rsk flash rs-key-<tag>-default.uf2`.

To build locally, install [Nix](https://nixos.org/download/) with flakes
enabled. From the repository root, run

```sh
nix develop
bash scripts/build.sh
cp target/trustzone/combined.uf2 firmware.uf2
```

The builder includes the [partition table](build.md#the-partition-table).
For a manual toolchain, install Rust with `rustup`, run
`rustup target add thumbv8m.main-none-eabihf` and install picotool ≥ 2.0
and the Python dependencies from `flake.nix`. [Build options](build.md)
covers `PRESENCE_PIN` for a separate button and `no-touch` for isolated
test builds. Keep physical confirmation enabled on a key you use.

</details>

<span id="3-set-a-pin-recommended"></span>

## Set a PIN

Your browser can offer to set a FIDO PIN when you create your first passkey.
You can also run `rsk fido set-pin` with the [CLI](guides/cli.md).
On a [touchscreen](guides/display.md), open **Settings → Security → Set FIDO PIN**.
The device PIN protects the menus and is separate from the FIDO PIN.

After three wrong FIDO PIN attempts, unplug the key and reconnect it.
After eight wrong attempts in total, the only recovery is a
[FIDO reset](guides/fido2.md#factory-reset), which erases your FIDO credentials.

<span id="4-enroll-something"></span>

## Sign in

1. Open the [WebAuthn Playground](https://demo.rskey.dev/) and use a test name.
   For a physical key, leave the virtual board closed. If it's already open,
   choose **Close** so the browser can ask for your USB key.
2. Choose **Create passkey**. Select the security key in the browser if asked.
   Enter your FIDO PIN when prompted. Press **BOOT** on the RP2350-One, or
   check the site and account on the touchscreen and tap **Save**.
3. Choose **Authenticate**. Use the same key and confirm again. On the
   touchscreen, keep your finger on **Hold to approve** until the bar fills.

When the Playground shows **Signature verified**, you're signed in.
Open the inspector to review the request and response.

## If the key doesn't appear

**Missing drive or failed copy.** Check that the cable carries data and
reconnect while holding **BOOT**. Try `picotool load -v firmware.uf2`
followed by `picotool reboot`. It talks to the boot ROM over PICOBOOT.
The drive accepts only UF2 blocks. macOS sidecar files, buffered writes
or a reboot on the last block can interrupt a copy.

<span id="check-the-board-from-a-terminal"></span>

**Missing key after reboot.** Run `rsk status` to check FIDO, Secure Boot and
backup status. On [Linux](linux.md), check the udev rules. OpenPGP, PIV
and OATH over CCID also need `pcscd` and a polkit rule.

The default USB ID is `1209:F1D2` and the PC/SC reader name includes
`RS-Key`. Automatic detection by `ykman info` and Yubico Authenticator
requires a local [`VIDPID=Yubikey5` build](build.md).

<span id="check-the-board-in-picoforge"></span>

<details>
<summary>Check the key in PicoForge</summary>

[PicoForge](https://github.com/librekeys/picoforge) shows the firmware
build, FIDO2 status, storage use, LEDs and boot mode. On a default build,
look for `1209:F1D2` under **VID:PID**.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="images/picoforge-overview-dark.webp">
  <img src="images/picoforge-overview-light.webp" loading="lazy" alt="PicoForge Device Overview with USB identity, PIN status and storage use">
</picture>

The app also manages passkeys, PIV, OpenPGP, OTP slots, the audit journal,
backup, soft-lock and attestation. It uses the same [hardware settings
record](protocol.md#11-integration-notes-for-picoforge) as `rsk hw`.
Read [production setup](production.md) before changing boot mode.

</details>

<span id="5-back-up-your-identity-optional-but-wise"></span>

## Keep a way back in

For an account you care about, [register a second key](guides/backup-key.md)
while you still have access. A [seed backup](guides/seed-backup.md)
can restore non-resident SSH and second-factor credentials. It cannot
restore resident passkeys, OpenPGP keys or PIV keys.

<details>
<summary>Back up the FIDO seed</summary>

Use a trusted computer. Anyone with the words can restore your deterministic
credentials. Run `rsk backup export --scheme bip39` and record all 24 words
privately. Only then run `rsk backup finalize` to close the export window.
To restore the seed on a fresh board, use `rsk backup restore`.

</details>

## Where next

[Set up SSH](guides/ssh.md#enroll), [sign Git commits](guides/git.md) or
[configure OpenPGP](guides/openpgp.md). See the [FIDO guide](guides/fido2.md)
for passkeys and second-factor logins.
