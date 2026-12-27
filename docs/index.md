<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# RS-Key

Turn an RP2350 or RP2354 board into a USB security key. Press a button
to confirm a sign-in, or use a touchscreen to check the site and account
before you approve.

<span id="start-here"></span>
<span id="set-up-a-board"></span>

## First sign-in

**With a board**, [choose an image](hardware.md) and follow the
[quick start](quickstart.md) to install it and sign in. You can flash
a released image without a compiler.

**Without a board**, select the virtual touchscreen in the
[WebAuthn Playground](https://demo.rskey.dev/). Choose **Create passkey**,
then **Authenticate**. The inspector shows what the key signed.

> **Use a test account.** RS-Key is experimental and has had no independent
> security audit. The chip has no dedicated secure element. Read the
> [threat model](threat-model.md) and [limitations](limitations.md)
> before using real credentials.

<span id="use-and-protect-your-key"></span>

## Set up your key

![Waveshare RP2350-One with a BOOT button for confirming requests](images/rp2350-one.webp)

- [Set a FIDO PIN](guides/fido2.md#set-a-pin-first) or
  [use the touchscreen](guides/display.md). For smart cards, check the
  [Linux](linux.md) or [Windows](windows.md) setup first.
- Configure the key with the [CLI](guides/cli.md) or
  [terminal dashboard](guides/tui.md). For a service that expects a keyboard,
  see [OTP slots](guides/otp.md).
- [Register a backup key](guides/backup-key.md) to keep access if you lose
  the first one. A [seed backup](guides/seed-backup.md) restores only
  deterministic credentials. It cannot restore resident passkeys.
- Read [production setup](production.md) before you enable Secure Boot
  or provision the OTP master key. Writing fuses is irreversible.

<span id="try-it-without-hardware"></span>

## Test your application

[Run a display firmware file in a browser](https://docs.rskey.dev/emulator/web.html) to try the
touchscreen. To use a key with your own app, connect the
[desktop emulator](https://docs.rskey.dev/emulator/overview.html) over USB/IP.
Download [rsk-emu](https://github.com/RS-Key/rsk-emu/releases) or
[build it from source](https://docs.rskey.dev/emulator/install/source.html). Then [try a local sign-in](https://docs.rskey.dev/emulator/first-key.html),
[run an existing test suite](https://docs.rskey.dev/emulator/existing-tests.html) or
[control the key from Python or TypeScript](https://docs.rskey.dev/emulator/sdk.html).

<span id="what-it-is-plainly"></span>

## Work on the firmware

[Build from source](build.md), [verify a release](releases.md) or
[follow a USB request through the firmware](architecture.md).
For client integrations, see the [host protocol](protocol.md) and
[interoperability results](https://github.com/RS-Key/RS-Key/blob/main/assurance/reports/interop.md).

<span id="license"></span>

[Source and license](https://github.com/RS-Key/RS-Key) · [Contributing](https://github.com/RS-Key/RS-Key/blob/main/CONTRIBUTING.md) · [Security policy](https://github.com/RS-Key/RS-Key/blob/main/SECURITY.md) · [Compliance](https://github.com/RS-Key/RS-Key/blob/main/COMPLIANCE.md)
