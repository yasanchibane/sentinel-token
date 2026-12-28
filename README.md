<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

<p align="center">
  <a href="https://rskey.dev/">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="https://raw.githubusercontent.com/RS-Key/.github/8ef401e499b16b30350b83956924eb3f6fbdd02f/profile/assets/cover-dark.webp">
      <img src="https://raw.githubusercontent.com/RS-Key/.github/8ef401e499b16b30350b83956924eb3f6fbdd02f/profile/assets/cover-light.webp" width="100%" alt="RS-Key firmware on a Waveshare RP2350-One and a touchscreen key asking you to approve a GitHub sign-in">
    </picture>
  </a>
</p>

**RS-Key** is Rust firmware that turns an RP2350 or RP2354 board into a
USB security key. Use it for passkeys, SSH, Git signing, OpenPGP, PIV
and one-time codes.

**[Try the demo](https://demo.rskey.dev/)** · [Flash a board](https://flash.rskey.dev/) · [Documentation](https://docs.rskey.dev/) · [Releases](https://github.com/RS-Key/RS-Key/releases)

> **Use a test account first.** RS-Key is experimental and has had no
> independent security audit. Neither chip has a dedicated secure element.
> Read the [threat model](docs/threat-model.md) and [limitations](docs/limitations.md)
> before trusting the key with real credentials.

<a id="quick-start"></a>

## First sign-in

If you don't have a board, open the [WebAuthn Playground](https://demo.rskey.dev/)
and select the virtual touchscreen. Create a test passkey, then choose
**Authenticate** to sign in with it.

For a physical key, [match the firmware to your board](docs/hardware.md)
and follow the [quick start](docs/quickstart.md). On a Waveshare RP2350-One,
press **BOOT** to confirm. On a [touchscreen](docs/guides/display.md),
check the site and account before you approve.

A seed backup cannot restore resident passkeys. Register a
[second key](docs/guides/backup-key.md) for accounts you need to keep.
Read [production setup](docs/production.md) before enabling Secure Boot
or writing OTP fuses. Fuse writes are permanent.

<a id="build-it-yourself"></a>

## Build the firmware

Install [Nix](https://nixos.org/download/) with flakes enabled. From the repository root, run

```sh
nix develop -c bash scripts/build.sh
```

The default build targets the 4 MiB RP2350-One. The combined TrustZone
image is `target/trustzone/combined.uf2`. See [build options](docs/build.md)
for other boards and [release verification](docs/releases.md) to reproduce a build.

[Architecture](docs/architecture.md) · [Host protocol](docs/protocol.md) · [Tests](docs/testing.md) · [Contributing](CONTRIBUTING.md) · [Report a vulnerability](SECURITY.md)

<a id="host-tools"></a>

## Tools

- Configure a key with the [CLI](https://github.com/RS-Key/rsk-cli)
  or [terminal dashboard](https://github.com/RS-Key/rsk-tui).
  [PicoForge](https://github.com/librekeys/picoforge) offers a graphical interface.
- Test an application with [rsk-emu](https://github.com/RS-Key/rsk-emu).
  [Start a virtual key](docs/emulator/overview.md) or [run display firmware in a browser](docs/emulator/web.md).
  Automate it with the [Python](https://github.com/RS-Key/python-rs-key-sdk)
  or [TypeScript](https://github.com/RS-Key/typescript-rs-key-sdk) SDK.
- Find the [web flasher](https://github.com/RS-Key/flasher),
  [Playground](https://github.com/RS-Key/demo) and
  [3D models](https://github.com/RS-Key/landing) in the [RS-Key organization](https://github.com/RS-Key).

## License

[AGPL-3.0-only](LICENSE). RS-Key reimplements Pol Henarejos's
[pico-keys](https://github.com/polhenarejos) firmware family in Rust.
See [NOTICE](NOTICE), [license obligations](COMPLIANCE.md) and
[why I built RS-Key](docs/motivation.md). Yubico, Nitrokey and
Raspberry Pi have no affiliation with RS-Key and do not endorse it.
