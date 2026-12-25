# RS-Key

[![ci](https://github.com/TheMaxMur/RS-Key/actions/workflows/ci.yml/badge.svg)](https://github.com/TheMaxMur/RS-Key/actions/workflows/ci.yml)
[![deep-checks](https://github.com/TheMaxMur/RS-Key/actions/workflows/deep-checks.yml/badge.svg)](https://github.com/TheMaxMur/RS-Key/actions/workflows/deep-checks.yml)
[![docs](https://github.com/TheMaxMur/RS-Key/actions/workflows/pages.yml/badge.svg)](https://docs.rskey.dev/)
[![OpenSSF Best Practices](https://www.bestpractices.dev/projects/14195/badge)](https://www.bestpractices.dev/projects/14195/silver)

**RS-Key** turns a Raspberry Pi **RP2350** board into a USB security key.
Use passkeys in the browser, authenticate with `ssh`, sign `git` commits,
work with GPG and PIV, or generate TOTP codes.

[Quick start](#quick-start) · [Emulator](#no-board-run-the-emulator) · [Documentation](https://docs.rskey.dev/)

| | |
|---|---|
| **What this is** | Firmware. A `.uf2` file you drop onto a board. Nothing here is for sale. |
| **What you need** | Any RP2350 board (from about $5) and a USB cable. No soldering, no programmer, no toolchain. |
| **What you get** | A USB authenticator your browser, `ssh`, `gpg` and `ykman` already know how to talk to. |

![What RS-Key is: any RP2350 board, plus this firmware, gives you passkey and WebAuthn logins, ssh and git signing, an OpenPGP card for gpg, a PIV smart card, and TOTP codes](docs/images/what-it-is.svg)

> **Experimental firmware.** RS-Key has had no external security audit.
> The RP2350 lacks a secure element. Protection against theft depends on
> the OTP and Secure Boot settings you apply. Read the
> [threat model](docs/threat-model.md) and [limitations](docs/limitations.md)
> before using real credentials. Avoid storing credentials you cannot
> afford to lose or have stolen.

## Quick start

Choose a released image for your board. No toolchain is required.
Without hardware, you can [run the emulator](#no-board-run-the-emulator).

### Easy way: use the web flasher

Open the [RS-Key Web Flasher](https://flash.rskey.dev/) in a desktop
Chromium browser such as Chrome or Edge. It guides you through downloading,
verifying, signing and flashing the firmware.

### Manual way

Choose the image that matches your board and flash size.

| Your board | Image |
|---|---|
| Most RP2350 boards, 4 MB flash | `default` |
| 2 MB flash (Seeed XIAO RP2350, Waveshare RP2350-Zero-CM) | `2mb` |
| Bitmerse Romu | `romu` |
| Token2 Pico (16 MiB, PIN+) | `token2-pico` |
| 16 MB flash (TenStar RP2350-USB) | `16mb` |
| Waveshare RP2350-Touch-LCD-2.8 | `display` |

1. Download the newest **`rs-key-<version>-default.uf2`** or the matching variant
   from the [releases page](https://github.com/TheMaxMur/RS-Key/releases/latest).
2. Hold the board's **BOOT** button while you plug it in. A drive named
   `RP2350` appears.
3. Copy the `.uf2` onto that drive. The board reboots as a security key.
4. Go to [webauthn.io](https://webauthn.io) and register a passkey. The browser
   walks you through setting a PIN the first time. Press **BOOT**
   when prompted for a touch.

The other ten images change firmware behavior, including post-quantum
algorithms, the FIPS profile, `alwaysUv` and PIN hardening. The
[release guide](docs/releases.md) lists all images and explains how
to verify the cosign signature and reproduce a build.

See the [full walkthrough](docs/quickstart.md) for PIN, `ssh` and `gpg`
setup. Linux users should [configure smart-card access](docs/linux.md)
before using the CCID applets.

### Configure the key

[PicoForge](https://github.com/librekeys/picoforge), a third-party desktop
app from librekeys, reads device status and writes the same settings as
the `rsk` CLI. See [Host tools](#host-tools).

<p align="center">
  <img src="docs/images/picoforge-overview.webp" width="720" alt="PicoForge Device Overview showing RS-Key v0.5.0, storage usage, FIDO2 PIN status, LED settings and boot mode"><br>
  <sub>This key already has a PIN and uses the optional <code>Yubikey5</code> USB identity (<code>1050:0407</code>). The default build uses <code>1209:F1D2</code>.</sub>
</p>

On the display board below, enter the PIN and confirm on the touchscreen.
On a plain RP2350 board, enter the PIN on the host and press the physical
button. The rest of the flow is the same.

<p align="center">
  <img src="assets/webauthn-demo.gif" width="240" alt="Registering a passkey on webauthn.io with the trusted-display build: the device screen shows a Device PIN pad, then an Approve / Save-passkey prompt, and the browser confirms you are logged in. The PIN and the approval both happen on the device's own screen"><br>
  <sub>Step 4 on the <code>display</code> image: the PIN and the Approve/Deny happen on the device's own screen</sub>
</p>

## What it supports

| Interface | Uses |
|---|---|
| FIDO2 / WebAuthn / U2F | Passkeys, two-factor logins and `ssh ed25519-sk` |
| OpenPGP card 3.4 | Sign, decrypt and authenticate with `gpg` using EC or RSA |
| PIV | X.509 smart card via PKCS#11. `ykman piv` needs the optional `VIDPID=Yubikey5` build. |
| OATH | TOTP and HOTP codes. `ykman oath` and Yubico Authenticator require `VIDPID=Yubikey5`. |
| Yubico-style OTP | Four slots and a USB keyboard interface that types the code |

You can back up the FIDO master seed as BIP-39 words or SLIP-39 shares.
Soft-lock encrypts the seed in flash with a key only you hold. The device
also supports an on-device audit journal and enterprise attestation
provisioned by your organization.

**Experimental post-quantum FIDO2.** RS-Key implements ML-DSA-44
(COSE −48), ML-DSA-65 (−49) and ML-DSA-87 (−50). Its in-tree FIPS 204
implementation streams matrix A to reduce stack use so the category-5 set
fits the RP2350. Advertisement in getInfo is off by default because
some browsers reject unknown algorithm IDs. The module has no FIPS validation.

Flash capacity limits storage to at most 256 resident passkeys, 255 OATH
accounts, 24 PIV slots and 4 OTP slots. See the [feature guides](docs/guides/)
and [build options](docs/build.md).

```mermaid
---
config:
  theme: base
  fontFamily: Geist, system-ui, sans-serif
  flowchart:
    curve: linear
    padding: 12
    nodeSpacing: 30
    rankSpacing: 44
  themeCSS: |
    .node rect { rx: 8px; ry: 8px }
    @media (prefers-color-scheme: dark) {
      .node rect, .node polygon { fill: #1b1c1c; stroke: #484c4e }
      .nodeLabel, .nodeLabel p { color: #e7e8e5 }
      .flowchart-link { stroke: #80abc9 }
    }
  themeVariables:
    primaryColor: "#f8fbff"
    primaryBorderColor: "#87b4ec"
    primaryTextColor: "#101a2b"
    lineColor: "#497cb6"
---
flowchart TD
    host["Host software<br/>browser · ssh · gpg · ykman · rsk / rsk-tui"]
    host -->|USB| usb["Composite USB device"]
    usb --> fido["FIDO HID"]
    usb --> ccid["CCID (smart-card)"]
    usb --> kbd["Keyboard (OTP typing)"]
    fido & ccid & kbd --> applets["Applets: FIDO2/U2F · OpenPGP · PIV · OATH · OTP · mgmt"]
    applets --> core["Master seed · TRNG · flash store"]
    core --> rp["RP2350 (no secure element)"]
```

## What it does not protect against

- **Physical attacks.** The RP2350 lacks a secure element. The model
  excludes decapping, microprobing, fault injection beyond the on-chip
  glitch detectors, power/EM side channels and flash-emulation TOCTOU.
  Choose a certified key if you need protection against a funded lab.
- **Compromised host.** While the key is connected and unlocked, the
  host can perform operations you have authorized.
- **Flash dumps before provisioning.** At-rest protection depends on
  fusing the OTP master key. See the production section below.

See the [threat model](docs/threat-model.md) for the full scope.

## Hardware

Use an RP2350 board with USB. The **Waveshare RP2350-One** is the
development and test board. It has a WS2812 status LED on GPIO16.
Boards without an LED also work. You can configure flash size, LED pin
and presence-button GPIO at build time. See the [hardware guide](docs/hardware.md).

<p align="center">
  <img src="assets/hero-boards.jpg" width="330" alt="Three RS-Key boards on a blueprint background: a bare RP2350 USB stick, the trusted-display variant showing its Home &quot;Ready&quot; screen (USB connected, Device PIN set, 2 passkeys), and a Waveshare RP2350-One"><br>
  <sub>Three boards, one firmware: stick · trusted display · RP2350-One</sub>
</p>

## Documentation

Read the [source Markdown](docs/) or visit **<https://docs.rskey.dev/>**.

| | |
|---|---|
| [Quick start](docs/quickstart.md) | flash, enroll, first login |
| [Hardware](docs/hardware.md) | supported boards and build knobs |
| [Build options](docs/build.md) | every flag: VID/PID presets, version, touch, PQC, FIPS profile |
| [Production setup](docs/production.md) | OTP fuses + secure boot, step by step (**irreversible**) |
| [Feature guides](docs/guides/) | FIDO2, SSH, OpenPGP, PIV, OATH, OTP, backup, soft-lock, LED, audit, … |
| [Threat model](docs/threat-model.md) · [Limitations](docs/limitations.md) | what it protects against, and what it does not |
| [Architecture](docs/architecture.md) · [`unsafe` audit](docs/unsafe.md) | how it's built; every `unsafe` site |
| [Testing](docs/testing.md) | host tests, fuzzing, and client compatibility |
| [Linux setup](docs/linux.md) · [Motivation](docs/motivation.md) | pcscd/udev/polkit; why this exists |

## Build it yourself

To reproduce a release byte for byte, follow the
[release guide](docs/releases.md). To build locally, run the commands below.

```sh
git clone https://github.com/TheMaxMur/RS-Key && cd RS-Key
nix develop                       # toolchain, picotool, host tools, everything

bash scripts/build.sh
# combined Secure + Non-secure image, with the storage partition fence
cp target/trustzone/combined.uf2 firmware.uf2

# hold BOOTSEL, plug the board in, then flash, either way:
cp firmware.uf2 /Volumes/RP2350/                    # macOS drag-and-drop; Linux: the mounted RP2350 volume
picotool load -v firmware.uf2 && picotool reboot    # more robust; verifies the write (use if cp flakes)
```

Reconnect the board. It appears as a composite USB authenticator. The
default TrustZone build uses the BOOTSEL button for FIDO touch prompts.
Automated test suites need `--features no-touch`. For flash size, LED
pin, USB identity and other settings, see [build options](docs/build.md).

## Development setup

`nix develop` supplies Rust with the `thumbv8m.main-none-eabihf` target,
`picotool`, Python host tools and security checks. CI uses the same
commands for the per-commit checks and pre-PR assurance checks.

```sh
nix develop -c ./scripts/check.sh            # fmt, clippy, host tests, firmware builds, audit, deny, betterleaks
nix develop -c ./scripts/check-assurance.sh  # TLA+ plumbing, registries against prose
```

See [CONTRIBUTING.md](CONTRIBUTING.md) and [docs/testing.md](docs/testing.md).

### No board? Run the emulator

[RS-Key Emulator](docs/emulator/overview.md) connects a virtual key
directly to your workstation. After setting up the OS USB client, launch
the window from a checkout on Linux or macOS and click **Start key**.

```sh
nix run .#rsk-emu
```

Run your application normally. Choose **Native** for the Rust applets or
**Picoem** to boot the firmware. The same executable supports the terminal,
including on a machine without a graphical session.

```sh
rsk-emu start
rsk-emu status
rsk-emu touch
rsk-emu stop
```

Send `touch` while the application is waiting. See the
[setup instructions](docs/emulator/overview.md#start-here) for your OS or
[automate a touch](docs/emulator/sdk/input.md) with the SDK.

Keep this key for testing. Its credentials can be copied with the store.
See [protocol and firmware tests](docs/emulator/protocol-tests.md)
for `rsk-emu raw`.

## Production / secure boot (irreversible — read first)

> **Writing one-time-programmable (OTP) fuses is permanent.** A mistake
> can leave the board unable to boot. Once Secure Boot is enforced,
> updates require signed images.
> Read [production setup](docs/production.md) in full before starting.

The default firmware supports drag-and-drop flashing and derives its
at-rest key on the device. Production provisioning enables Secure Boot
so only images you sign can run. It also fuses a random master key into
RP2350 OTP to protect device-sealed secrets against a flash dump.

```mermaid
---
config:
  theme: base
  fontFamily: Geist, system-ui, sans-serif
  flowchart:
    curve: linear
    padding: 12
    nodeSpacing: 30
    rankSpacing: 44
  themeCSS: |
    .node rect { rx: 8px; ry: 8px }
    @media (prefers-color-scheme: dark) {
      .node rect, .node polygon { fill: #1b1c1c; stroke: #484c4e }
      .cluster rect { fill: #202121; stroke: #393b3b }
      .nodeLabel, .nodeLabel p { color: #e7e8e5 }
      .flowchart-link { stroke: #80abc9 }
    }
  themeVariables:
    primaryColor: "#f8fbff"
    primaryBorderColor: "#87b4ec"
    primaryTextColor: "#101a2b"
    lineColor: "#497cb6"
    clusterBkg: "#ffffff"
    clusterBorder: "#cdd7e3"
    titleColor: "#0069e5"
---
flowchart LR
    subgraph dev["Default (development)"]
      d1["drag-and-drop UF2"] --> d2["flash-derived key"] --> d3["boots any image"]
    end
    subgraph prod["Production (opt-in)"]
      p1["sign UF2<br/>picotool seal"] --> p2{{"burn OTP fuses<br/>IRREVERSIBLE"}} --> p3["secure boot:<br/>only your signed images"]
    end
```

## Host tools

The development shell puts two commands on `PATH`.

- **`rsk`** is the Python CLI. Try `rsk status`, `rsk backup`, `rsk lock`,
  `rsk secure-boot`, `rsk otp`, `rsk fido`, `rsk led` or `rsk reboot`.
  See `rsk --help` for all commands.
- **`rsk-tui`** is a terminal dashboard for routine checks and a few
  in-band actions. Run `rsk-tui --demo` without hardware. See the
  [guide](docs/guides/tui.md).

Outside the shell, install `rsk` on Python ≥ 3.9 with [uv](https://docs.astral.sh/uv/)
or pip. Run `uvx --from ./tools rsk status`, `uv tool install ./tools` or
`pipx install ./tools`. The [tools guide](tools/README.md) lists native
library requirements.

**`rsk-wipe` erases flash.** Build and flash this RAM-only image when
you need an empty board for testing. It has no executable on `PATH`.
See [rsk-wipe/README.md](rsk-wipe/README.md).

### Third-party tools

- **[PicoForge](https://github.com/librekeys/picoforge)** from librekeys
  configures the same `phy` record as `rsk hw`. See the
  [host protocol](docs/protocol.md#11-integration-notes-for-picoforge).
- **[Telesma](https://github.com/go-ctap/app)** is a desktop workbench for
  inspecting and managing a local FIDO2/CTAP authenticator. It uses
  [`go-ctap/ctap`](https://github.com/go-ctap/ctap), an independent
  CTAP 2.0–2.3 stack. Developers can compare its parsing with libfido2
  and python-fido2. RS-Key testing is still pending (`⏳` in the
  [interop report](assurance/reports/interop.md#fido2--webauthn--u2f)).

## Limitations (short list)

- **No secure element.** OTP + secure boot is real hardening, but physical
  attacks are out of scope.
- **Seed backup covers the deterministic identity only** — resident passkeys,
  OpenPGP and PIV keys do not survive a board swap.
- **No brainpoolP512r1 / X448 / Ed448** OpenPGP curves (no mature `no_std` Rust
  arithmetic yet); brainpoolP256r1 and P384r1 are supported.
- The default USB identity is **RS-Key's own** [pid.codes allocation](https://pid.codes/1209/F1D2/) `0x1209:0xF1D2`;
  the YubiKey USB identity that `ykman` / Yubico Authenticator auto-recognize is
  the opt-in `VIDPID=Yubikey5` build, not for distribution.

Details and reasoning: [docs/limitations.md](docs/limitations.md).

## License

**AGPL-3.0-only** — see [LICENSE](LICENSE), [NOTICE](NOTICE), and
[COMPLIANCE.md](COMPLIANCE.md). RS-Key is a from-scratch Rust reimplementation of
the AGPL-3.0-**only** [pico-keys](https://github.com/polhenarejos) firmware
family (pico-fido / pico-openpgp / pico-keys-sdk) by Pol Henarejos; the upstream
grant is version-3-only, so RS-Key inherits it and so must forks. Not affiliated
with or endorsed by Yubico, Nitrokey, or Raspberry Pi. See [motivation](docs/motivation.md).

<sub>The name: **R**aspberry **S**ecurity **Key**, and a nod to Rust. Nothing to
do with RSA. The crates and the CLI shorten it to `rsk`.</sub>
