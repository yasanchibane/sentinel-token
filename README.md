<h1 align="center">sentinel-token</h1>

<p align="center">
  <img src="assets/theme/favicon.svg" width="96" alt="sentinel-token logo">
</p>

<p align="center">Rust firmware that turns a Raspberry Pi RP2350 board into a USB security key for passkeys, SSH, Git signing, OpenPGP, PIV and one-time codes.</p>

<p align="center">
  <a href="https://github.com/yasanchibane/sentinel-token"><img src="https://img.shields.io/github/stars/yasanchibane/sentinel-token?style=social" alt="GitHub stars"></a>
  <a href="https://github.com/yasanchibane/sentinel-token"><img src="https://img.shields.io/github/last-commit/yasanchibane/sentinel-token" alt="Last commit"></a>
  <a href="https://github.com/yasanchibane/sentinel-token/issues"><img src="https://img.shields.io/github/issues/yasanchibane/sentinel-token" alt="Open issues"></a>
  <a href="https://github.com/yasanchibane/sentinel-token"><img src="https://img.shields.io/github/languages/top/yasanchibane/sentinel-token" alt="Top language"></a>
</p>

## Table of contents

- [Introduction](#introduction)
- [What it does](#what-it-does)
- [Features](#features)
- [Quick start / Installation](#quick-start--installation)
- [Usage](#usage)
- [Project structure](#project-structure)
- [Development](#development)
- [Contributing](#contributing)
- [License](#license)
- [Provenance and credits](#provenance-and-credits)

## Introduction

sentinel-token is a repository that mirrors the RS-Key project, a Rust firmware for RP2350 and RP2354 boards. The firmware is built as a `no_std` image and runs on the board as a USB security key. The same code base also covers host-side tooling for testing, a display applet set for touchscreen boards, and a large body of verification artifacts.

> **Use a test account first.** The upstream project describes RS-Key as experimental and states that it has had no independent security audit. Neither chip has a dedicated secure element. Do not trust the key with real credentials until you have read the threat model and limitations documents of the upstream project.

## What it does

Once flashed, the board presents itself over USB as a security key. Host applications can use it for:

- **WebAuthn / FIDO2 logins** and passkeys, including FIDO U2F
- **SSH and Git commit signing**
- **OpenPGP** smart-card operations
- **PIV** smart-card operations
- **TOTP-style one-time codes**

The default build targets the 4 MiB Waveshare RP2350-One. Boards with a touchscreen can show a display interface for approving requests.

## Features

| Area | What the code provides |
| --- | --- |
| Authentication | FIDO/CTAP support in `crates/rsk-device/src/ctap.rs` and `ctap_fido`-style CCID bridging in `ccid_fido.rs` |
| Smart-card transport | CCID handling in `crates/rsk-device/src/ccid.rs` |
| User presence | Button confirmation logic in `presence.rs` and `click.rs`; BOOT button confirmation on the RP2350-One |
| Touchscreen UI | Applets for key admin, OpenPGP admin, PIV admin and public QR codes in `crates/rsk-display` |
| Cryptography | Symmetric, hash, MAC, KDF, DRBG, ChaCha20-Poly1305, DES and ML-KEM modules in `crates/rsk-crypto` |
| Elliptic curves | Precomputed comb tables for P-384, P-521 and Brainpool in `crates/rsk-ec` |
| Seed phrases | BIP-39 wordlist and helpers in `crates/rsk-bip39` |
| Device configuration | Locking and recovery logic in `crates/rsk-devconf` |
| TrustZone | Combined TrustZone image built to `target/trustzone/combined.uf2` |
| Verification | Assurance models, Kani harnesses and TLC logs under `assurance/` |

The upstream README also warns about the following:

- A seed backup **cannot** restore resident passkeys. Register a second key for accounts you need to keep.
- Secure Boot and OTP fuse writes are **permanent**. Read the production setup guidance before enabling them.

## Quick start / Installation

Building the firmware is the only documented path in this repository. Prebuilt images are not included in this file tree.

Requirements:

- [Nix](https://nixos.org/download/) with flakes enabled
- A Git client
- A supported board, such as the Waveshare RP2350-One, if you want to flash hardware

Clone and build:

```sh
git clone https://github.com/yasanchibane/sentinel-token.git
cd sentinel-token
nix develop -c bash scripts/build.sh
```

On success, the combined TrustZone image is written to:

```text
target/trustzone/combined.uf2
```

To use a physical key, copy that `.uf2` file onto the board while it is in BOOT mode, following the flashing steps for your board in the upstream documentation.

## Usage

Build the default firmware:

```sh
nix develop -c bash scripts/build.sh
```

Check the Rust workspace (the repository includes a `nextest` configuration):

```sh
cargo nextest run
```

Once a key is flashed, you can try it with any FIDO2-aware service. The upstream project suggests testing first with a throwaway account:

1. Open a WebAuthn test page or a test account on a service that accepts security keys.
2. Register a new passkey and select the key as the authenticator.
3. Confirm presence on the board by pressing BOOT, or by touching the screen on touchscreen models.
4. Sign in with the passkey to confirm the round trip works.

Host-side tools that the upstream project documents separately include a command-line configuration tool, a terminal dashboard, a graphical configuration app, a virtual key emulator, and Python and TypeScript SDKs. They are not part of this repository.

## Project structure

| Path | Purpose |
| --- | --- |
| `crates/rsk-device/` | Core device logic: CTAP, CCID, USB configuration, presence, reboot and transport sessions |
| `crates/rsk-display/` | Touchscreen UI, PIN entry, backup pages, status screens and applet views |
| `crates/rsk-crypto/` | Cryptographic primitives and test vectors, including ML-KEM |
| `crates/rsk-ec/` | Elliptic-curve comb tables and build scripts for P-384, P-521 and Brainpool |
| `crates/rsk-bip39/` | BIP-39 wordlist and seed phrase code |
| `crates/rsk-devconf/` | Device configuration and lock handling |
| `crates/rsk-bench/` | Benchmark code |
| `assurance/` | Verification models, board test logs, and assurance reports |
| `.github/workflows/` | CI, CodeQL, fuzzing, mutation testing, integration and release workflows |
| `Cargo.toml`, `Cargo.lock` | Rust workspace manifest and locked dependencies |
| `CHANGELOG.md` | Release history of the upstream project |
| `SECURITY.md` | Vulnerability reporting policy |
| `COMPLIANCE.md` | License obligations |

<details>
<summary>Other top-level files and folders</summary>

- `AGENTS.md`, `CLAUDE.md`, `CODEX.md`: notes for AI coding agents
- `GOVERNANCE.md`, `CODE_OF_CONDUCT.md`: project governance and conduct
- `NOTICE`: third-party attribution
- `book.toml`: documentation build configuration
- `clippy.toml`: linter configuration
- `.config/nextest.toml`: test runner configuration
- `.cargo/config.toml`: Cargo build configuration
- `assets/`: theme, fonts and social images

</details>

## Development

Clone the repository and enter the Nix development shell:

```sh
git clone https://github.com/yasanchibane/sentinel-token.git
cd sentinel-token
nix develop
```

Run the firmware build script inside that shell:

```sh
bash scripts/build.sh
```

Run the test suite:

```sh
cargo nextest run
```

Run Clippy with the repository's configuration:

```sh
cargo clippy --all-targets
```

The `assurance/` directory holds model files and logs from formal and bounded verification runs. Those files are evidence, not a build input.

## Contributing

Contributions are welcome. To propose a change:

```sh
git checkout -b my-change
# make your edits
cargo nextest run
cargo clippy --all-targets
git commit -am "Describe your change"
git push origin my-change
```

Then open a pull request against `main` on https://github.com/yasanchibane/sentinel-token. Keep changes focused, and include tests for new behaviour. If you find a security issue, do not open a public issue; follow the process in `SECURITY.md`.

## License

This repository is licensed under the **GNU Affero General Public License v3.0 only (AGPL-3.0-only)**, as stated in the upstream project's `LICENSE` file. See `LICENSE` for the full text, `NOTICE` for attributions, and `COMPLIANCE.md` for license obligations.

## Provenance and credits

This repository mirrors **RS-Key**, a project by the RS-Key contributors that implements Rust firmware for RP2350 and RP2354 security keys. RS-Key states that it reimplements the firmware family of pico-keys in Rust, and that Yubico, Nitrokey and Raspberry Pi have no affiliation with the project and do not endorse it.

The commit history in this repository has been re-authored under the owner `yasanchibane`. The code, documentation and licensing come from the upstream RS-Key project, and all credit for the design and implementation

<!-- opensourceads:start -->
<a href="https://opensourceads.com/go/yasanchibane/sentinel-token"><picture><source media="(max-width: 1011px)" srcset="https://opensourceads.com/api/widget/yasanchibane/sentinel-token/card.svg?theme=light&part=stats&layout=mobile&strip=1" width="480"><source media="(max-width: 1199px)" srcset="https://opensourceads.com/api/widget/yasanchibane/sentinel-token/card.svg?theme=light&part=stats&layout=wide&strip=1" width="100%"><img align="top" width="70.93%" alt="yasanchibane/sentinel-token star, fork and clone history" src="https://opensourceads.com/api/widget/yasanchibane/sentinel-token/card.svg?theme=light&part=stats&layout=side&strip=1"></picture></a><a href="https://opensourceads.com/go/yasanchibane/sentinel-token"><picture><source media="(max-width: 1011px)" srcset="https://opensourceads.com/api/widget/yasanchibane/sentinel-token/card.svg?theme=light&part=ad&layout=mobile&strip=1" width="480"><source media="(max-width: 1199px)" srcset="https://opensourceads.com/api/widget/yasanchibane/sentinel-token/card.svg?theme=light&part=ad&layout=wide&strip=1" width="100%"><img align="top" width="29.06%" alt="yasanchibane/sentinel-token sponsor" src="https://opensourceads.com/api/widget/yasanchibane/sentinel-token/card.svg?theme=light&part=ad&layout=side&strip=1"></picture></a><a href="https://opensourceads.com"><picture><source media="(max-width: 1011px)" srcset="https://opensourceads.com/api/widget/yasanchibane/sentinel-token/card.svg?theme=light&part=footer&layout=mobile&strip=1" width="480"><source media="(max-width: 1199px)" srcset="https://opensourceads.com/api/widget/yasanchibane/sentinel-token/card.svg?theme=light&part=footer&layout=wide&strip=1" width="100%"><img align="top" width="100%" alt="Powered by OpenSourceAds" src="https://opensourceads.com/api/widget/yasanchibane/sentinel-token/card.svg?theme=light&part=footer&layout=side&strip=1"></picture></a>
<!-- opensourceads:end -->
