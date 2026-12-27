<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Summary

[Introduction](index.md)

# Getting started

- [Quick start](quickstart.md)
- [Hardware](hardware.md)
- [Build options](build.md)
- [Releases & verification](releases.md)
- [Supply chain](supply-chain.md)
  - [Build tools and release checks](build-evidence.md)
- [Linux host setup](linux.md)
- [Windows host setup](windows.md)

# Using the device

- [The `rsk` CLI](guides/cli.md)
- [FIDO2 / WebAuthn / U2F](guides/fido2.md)
- [SSH keys (`-sk`)](guides/ssh.md)
- [Git: signing + auth](guides/git.md)
- [OpenPGP card](guides/openpgp.md)
- [PIV](guides/piv.md)
- [Check older device-generated RSA keys](guides/rsa-key-check.md)
- [`age` encryption + secretspec](guides/age.md)
- [OATH — TOTP / HOTP](guides/oath.md)
- [OTP slots](guides/otp.md)
- [Seed backup](guides/seed-backup.md)
- [Backup key (pair)](guides/backup-key.md)
- [Soft-lock](guides/soft-lock.md)
- [LED](guides/led.md)
- [Trusted display](guides/display.md)
- [Terminal cockpit (rsk-tui)](guides/tui.md)
- [Audit journal](guides/audit.md)
- [Enterprise attestation](guides/attestation.md)
- [AAGUID & metadata](guides/aaguid-metadata.md)
- [Fleet tooling](guides/fleet.md)
- [FIPS-style profile](guides/fips.md)

# Production hardening

- [Production setup](production.md)
- [Signing keys](signing-keys.md)
- [OTP fuses (RP2350)](otp-fuses.md)
- [Anti-rollback](anti-rollback.md)

# Security

- [Threat model](threat-model.md)
- [Assurance case](assurance-case.md)
- [Limitations](limitations.md)
- [`unsafe` audit](unsafe.md)
- [Constant-time audit](ct-audit.md)
- [Formal model](formal.md)
  - [Assurance matrix](assurance-matrix.md)
  - [Assurance vector](assurance-vector.md)
  - [Bounds](assurance-bounds.md)
  - [Platform assumptions](platform-assumptions.md)
  - [Authorization slice design](authorization-slice.md)
  - [Token refinement pilot](token-refinement.md)
  - [Cross-reset refinement pilot](reset-refinement.md)
  - [Store refinement pilot](store-refinement.md)
  - [Verified compilation decision](verified-compilation.md)

# RS-Key Emulator

<!-- scripts/docs.sh resolves these links against the pinned rsk-emu manual. -->

- [Choose a task](https://docs.rskey.dev/emulator/overview.html)
  - [Try display firmware in a browser](https://docs.rskey.dev/emulator/web.html)
  - [Install on Linux](https://docs.rskey.dev/emulator/install/linux.html)
  - [Install on macOS](https://docs.rskey.dev/emulator/install/macos.html)
  - [Install on Windows](https://docs.rskey.dev/emulator/install/windows.html)
  - [Build from source](https://docs.rskey.dev/emulator/install/source.html)
- [Emulator CLI](https://docs.rskey.dev/emulator/cli.html)
  - [Your first key in the terminal](https://docs.rskey.dev/emulator/cli/first-key.html)
  - [Control a running key](https://docs.rskey.dev/emulator/control.html)
  - [CLI reference](https://docs.rskey.dev/emulator/reference/cli.html)
- [Desktop](https://docs.rskey.dev/emulator/desktop.html)
  - [Register and sign in](https://docs.rskey.dev/emulator/first-key.html)
  - [Desktop workspace](https://docs.rskey.dev/emulator/desktop/workspace.html)
  - [Button and touchscreen](https://docs.rskey.dev/emulator/desktop/input.html)
  - [Inspect Events](https://docs.rskey.dev/emulator/desktop/events.html)
  - [Requests and responses](https://docs.rskey.dev/emulator/desktop/exchanges.html)
  - [Share control](https://docs.rskey.dev/emulator/desktop/handoff.html)
- [Run existing tests](https://docs.rskey.dev/emulator/existing-tests.html)
  - [Use HID and PC/SC](https://docs.rskey.dev/emulator/integrations.html)
- [Test automation](https://docs.rskey.dev/emulator/ci.html)
  - [pytest](https://docs.rskey.dev/emulator/sdk/pytest.html)
  - [Playwright](https://docs.rskey.dev/emulator/sdk/playwright.html)
  - [Reports and retries](https://docs.rskey.dev/emulator/ci/reports.html)
- [How the emulator works](https://docs.rskey.dev/emulator/architecture.html)
  - [Native and picoem](https://docs.rskey.dev/emulator/backends.html)
  - [USB connections](https://docs.rskey.dev/emulator/connections.html)
  - [External hosts and VMs](https://docs.rskey.dev/emulator/external-usb.html)
- [Create a profile](https://docs.rskey.dev/emulator/profiles.html)
  - [Profile fields](https://docs.rskey.dev/emulator/reference/profile.html)
  - [PINs and verification](https://docs.rskey.dev/emulator/verification.html)
  - [Features and versions](https://docs.rskey.dev/emulator/builds.html)
- [Key library](https://docs.rskey.dev/emulator/library.html)
  - [Snapshots and copies](https://docs.rskey.dev/emulator/snapshots.html)
  - [Recover a key](https://docs.rskey.dev/emulator/recovery.html)
- [Control API v1](https://docs.rskey.dev/emulator/api.html)
  - [Actions](https://docs.rskey.dev/emulator/reference/actions.html)
  - [Status, events and errors](https://docs.rskey.dev/emulator/reference/events.html)
- [Record a session](https://docs.rskey.dev/emulator/recordings.html)
  - [Reproduce a failure](https://docs.rskey.dev/emulator/reproduction.html)
- [Protocol tests](https://docs.rskey.dev/emulator/protocol-tests.html)
  - [Firmware and attestation](https://docs.rskey.dev/emulator/firmware-tests.html)
- [Troubleshooting](https://docs.rskey.dev/emulator/troubleshooting.html)
  - [Compatibility](https://docs.rskey.dev/emulator/compatibility.html)
  - [Limits](https://docs.rskey.dev/emulator/limits.html)

# RS-Key SDK

- [Choose an SDK workflow](https://docs.rskey.dev/emulator/sdk.html)
  - [Python](https://docs.rskey.dev/emulator/sdk/python.html)
  - [asyncio](https://docs.rskey.dev/emulator/sdk/asyncio.html)
  - [Node.js and TypeScript](https://docs.rskey.dev/emulator/sdk/node.html)
  - [Input, waits and cancellation](https://docs.rskey.dev/emulator/sdk/input.html)
  - [Save and restore state](https://docs.rskey.dev/emulator/sdk/state.html)
- [SDK reference](https://docs.rskey.dev/emulator/sdk/reference.html)
  - [Call examples](https://docs.rskey.dev/emulator/sdk/operations.html)
  - [Options and records](https://docs.rskey.dev/emulator/sdk/fields.html)
  - [Python signatures](https://docs.rskey.dev/emulator/sdk/python-api.html)
  - [TypeScript declarations](https://docs.rskey.dev/emulator/sdk/typescript-api.html)

# Internals

- [Architecture](architecture.md)
- [Host protocol](protocol.md)
- [Testing](testing.md)
- [Reproducing the evidence](reproducing.md)
- [Versions](versioning.md)
- [Motivation](motivation.md)
- [Roadmap](roadmap.md)

<!-- The governance files (CONTRIBUTING, SECURITY, COMPLIANCE) live at the repo
     root and are linked from the Introduction page. They are intentionally not
     nav entries: mdBook does not support external URLs in SUMMARY.md (it rewrites
     .md -> .html and creates broken local stub files). -->
