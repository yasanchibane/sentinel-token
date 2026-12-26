<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# RS-Key host tools

The [emulator](emu/) implements the [Control API](../docs/emulator/api.md).
Its [compatibility tests](../tests/compat/) use the same
[fixtures](../tests/compat/contracts/) as the clients.

| Project | From the root of this checkout |
|---|---|
| [Device CLI](https://github.com/RS-Key/rsk-cli) | `nix run .#rsk -- --help` |
| [Terminal dashboard](https://github.com/RS-Key/rsk-tui) | `nix run .#rsk-tui -- --demo --once` |
| [Python SDK](https://github.com/RS-Key/python-rs-key-sdk) | `nix build '.#rs-key-sdk^dist' -o python` |
| [TypeScript SDK](https://github.com/RS-Key/typescript-rs-key-sdk) | `nix build '.#typescript-rs-key-sdk^dist' -o node` |

The [lock file](../flake.lock) selects a compatible revision of each client.
See the [build guide](../docs/build.md) to test a different checkout.
