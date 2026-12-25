<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# RS-Key

RS-Key is open-source firmware that turns a Raspberry Pi RP2350 board
into a USB security key. Register passkeys in your browser, sign in with
`ssh`, sign `git` commits, use GPG or PIV and generate TOTP codes.

**[Set up a board](quickstart.md)** · **[Try a virtual key](emulator/overview.md)** · **[Choose firmware](releases.md)**

| | |
|---|---|
| **What this is** | Firmware. A `.uf2` file you drop onto a board. Nothing here is for sale. |
| **What you need** | Any RP2350 board (from about $5) and a USB cable. No soldering, no programmer, no toolchain. |
| **What you get** | A USB authenticator your browser, `ssh`, `gpg` and `ykman` already know how to talk to. |

![What RS-Key is: any RP2350 board, plus this firmware, gives you passkey and WebAuthn logins, ssh and git signing, an OpenPGP card for gpg, a PIV smart card, and TOTP codes](images/what-it-is.svg)

> **RS-Key is experimental and has had no external security audit.**
> The RP2350 lacks a secure element. Protection against theft depends on
> the OTP and Secure Boot settings you apply. Read the
> [threat model](threat-model.md) and [limitations](limitations.md)
> before using real credentials. Avoid storing credentials you cannot
> afford to lose or have stolen.

## Start here

### Set up a board

Use the [hardware guide](hardware.md) to check your board and flash size.
The [release guide](releases.md) lists the images on the
[releases page](https://github.com/TheMaxMur/RS-Key/releases/latest).
Follow the [quick start](quickstart.md) to flash an image, set a PIN
and register a passkey. To compile your own firmware, see
[build options](build.md) for flags and environment variables.

### Try it without hardware

The [RS-Key Emulator](emulator/overview.md) connects a virtual key to your
operating system. [Sign in locally](emulator/first-key.md) or
[run existing tests](emulator/existing-tests.md). The [RS-Key SDK](emulator/sdk.md)
controls the same key from Python, asyncio, Node.js, pytest or Playwright.

### Use and protect your key

- [FIDO2](guides/fido2.md), [SSH](guides/ssh.md), [OpenPGP](guides/openpgp.md)
  and [PIV](guides/piv.md) cover sign-in, smart cards and signing.
- [OATH](guides/oath.md) and [OTP slots](guides/otp.md) cover one-time codes.
- [Seed backup](guides/seed-backup.md) and [soft-lock](guides/soft-lock.md)
  explain recovery and protection of the FIDO seed.
- Review the [threat model](threat-model.md), [limitations](limitations.md)
  and [`unsafe` audit](unsafe.md). Read [production setup](production.md)
  in full before enabling Secure Boot or provisioning the OTP master key.
  Fuse writes are **irreversible**.

## What it is, plainly

The firmware uses Rust (`no_std`, [embassy](https://embassy.dev)).
It implements FIDO2/WebAuthn/U2F, OpenPGP, PIV, OATH and Yubico-style OTP.
The repository includes host tools to configure and provision the key.
See the [interop report](https://github.com/TheMaxMur/RS-Key/blob/main/assurance/reports/interop.md)
for hardware tests with browsers, `ssh`, `gpg`, libfido2 and other clients.

**USB identity.** The default "RS-Key Security Key" uses VID `0x1209` and
PID `0xF1D2` from [pid.codes](https://pid.codes/1209/F1D2/).
The optional `VIDPID=Yubikey5` build uses VID `0x1050` and PID `0x0407`
so `ykman` and Yubico Authenticator recognize the "Yubico YubiKey" reader
without custom rules. Build `VIDPID=Yubikey5` locally for interoperability
only. The project never distributes that variant.

RS-Key has no secure element or hardware security certification. It cannot
replace an audited commercial key in production. Read the
[limitations](limitations.md). Yubico, Nitrokey and Raspberry Pi have no
affiliation with RS-Key and do not endorse it.

## License

AGPL-3.0-only. RS-Key is a from-scratch Rust reimplementation of the
AGPL-3.0-only [pico-keys](https://github.com/polhenarejos) firmware family, so it
inherits that license and cannot be relicensed. See
[NOTICE](https://github.com/TheMaxMur/RS-Key/blob/main/NOTICE) and
[COMPLIANCE.md](https://github.com/TheMaxMur/RS-Key/blob/main/COMPLIANCE.md).

[Contributing](https://github.com/TheMaxMur/RS-Key/blob/main/CONTRIBUTING.md) ·
[Security policy](https://github.com/TheMaxMur/RS-Key/blob/main/SECURITY.md) ·
[Licensing & compliance](https://github.com/TheMaxMur/RS-Key/blob/main/COMPLIANCE.md)
