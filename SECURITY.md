# Security policy

RS-Key is a hobby project maintained by one person. Please report any
issue that could compromise the authenticator's security privately.

## Reporting a vulnerability

Use GitHub's [private vulnerability reporting](https://github.com/TheMaxMur/RS-Key/security/advisories/new).
Do not open a public issue for anything exploitable.

### What to report

- PIN or touch requirement bypasses.
- Secret or seed extraction beyond the limits in the [threat model](docs/threat-model.md).
- Attestation or audit-checkpoint forgery.
- Secure Boot bypasses, cryptographic misuse or memory corruption
  reachable through USB parsers.

The [threat model](docs/threat-model.md) excludes physical extraction
from a board without the OTP lock, glitching the RP2350 itself and malware
using an unlocked host session. If the boundary is unclear, report
privately. A finding outside the model may become a public issue with
credit to the reporter.

### What to include

1. The firmware version and bcdDevice from `rsk inventory list`.
2. The board model.
3. Steps to reproduce the issue or a proof of concept.

A suggested fix is welcome and optional.

## What to expect

The maintainer usually acknowledges reports within a few days on a
best-effort basis. Severity determines how quickly a fix lands on `main`.
The advisory records the fix. Each firmware change increments bcdDevice,
which identifies affected builds.

## Supported versions

Only the tip of `main` receives fixes. There are no maintained release branches.
