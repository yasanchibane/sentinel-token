<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Create a device profile

Give a fresh key a known test PIN, choose which USB interfaces appear,
or start with a particular firmware build. A **profile** is a TOML file
that describes the starting point. Each key gets its own credentials
and counters. To repeat a test with an **already registered** passkey,
use a [snapshot](snapshots.md).

## Keep a profile in the desktop library

Open **Profiles → Create profile** and enter a **Profile name**.
Choose **Edit a copy** to start with a built-in template. Valid edits
save automatically in the local library. Wait for **Saved locally** or
choose **Done** to finish saving. Closing Profiles brings you back to
the same view. **New key** opens a key form with that profile.
From an open form, use **Browse profiles → Select** to keep the key
name and backend. Open **Manage library** for import and removal.

Use **Export** to write a new TOML file. The terminal command
`rsk-emu profile list` lists your saved profiles. Editing a library
profile updates that entry. Editing a copy leaves the original alone.

The desktop and `--profile` accept the same four read-only templates.

| Template | Reference | Starting configuration |
| --- | --- | --- |
| Everyday | `@builtin/everyday` | Button board with all three USB interfaces |
| Touchscreen | `@builtin/touchscreen` | Touch LCD with all three interfaces |
| FIDO only | `@builtin/fido-only` | Button board with FIDO HID only |
| Strict sign-in | `@builtin/strict-sign-in` | Touch LCD, [strict-up](builds.md), mandatory verification and a six-character minimum FIDO PIN |

For **Strict sign-in**, supply `screen_pin` and `client_pin` in a
[secrets file](#reuse-a-profile-with-different-values). This profile
requires a build with `strict-up`. The template contains only references.

In **Firmware**, search by feature name or description. **Show active**
keeps selected options and their dependencies in view. **Edit as text**
accepts a comma-separated list. In **Apps & LED**, turn on **Choose
enabled applications** to change the applet list or **Set idle LED
brightness** to provision a brightness level. Both require CCID.

Use **Review** to check the board, interfaces, USB identity, firmware,
applications, LED and PIN policy before export. The credential list shows
which fields you configured and hides the values and reference names.

Use [references](#reuse-a-profile-with-different-values) for secrets.
A literal PIN or other test secret disables autosave. Invalid edits
also leave the previous version intact. For a separate TOML file,
enter an unused path under **Export to** and click **Export .toml**.
Export writes literal test values in plain text and refuses to replace
an existing file.

## Pick an example

Choose a filename to jump to its TOML block. Copy the block into a
plain text file with that name, then run the commands in the same
directory. All values here are public test data.

| File | What you can test |
| --- | --- |
| [pin.toml](#give-alice-a-test-pin) | A FIDO Client PIN, minimum length and mandatory verification |
| [shared.toml](#reuse-a-profile-with-different-values) | The same policy with a different PIN per test |
| [usb.toml](reference/profile.md#expose-only-fido) | FIDO HID alone with a 15-second presence timeout |
| [apps.toml](reference/profile.md#provision-several-applets-together) | Card credentials, HOTP, application selection and the LED |
| [screen.toml](verification.md#verify-on-the-display) | Unlock the screen and verify a sign-in with different PINs |
| [strict.toml](builds.md#try-a-feature-on-both-backends) | Build a feature for Native and Picoem |

A file containing only `version = 1` gives you the factory settings
for the selected build. Choose Native or Picoem, the USB connection,
automatic answers and recording options when you start the key.

## Give Alice a test PIN

Use the editor or save the following as `pin.toml`.
Both routes produce the same settings.

```toml
version = 1

[fido]
pin = "04829071"
min_pin_length = 6
always_uv = true
```

Keep the quotes. The leading zero belongs to the PIN. This key starts
with an eight-digit Client PIN and a minimum length of six. With
`always_uv` set, the key requires verification even if a site would
accept a touch alone.

### In the desktop

1. Choose **New key → Create profile**. Keep the
   [button board and default USB interfaces](../images/emulator/builder.png).
2. In **PINs & secrets**, enable **FIDO Client PIN**. Leave **From file**
   clear and type `04829071`. The editor masks the digits on screen
   and writes them as text in the file.
3. Scroll inside the credentials list. Check **Minimum PIN length**,
   set it to **6** and check **Always require user verification**.
   These settings appear once you enable the Client PIN.
4. Enter `pin.toml` under **Export to** and choose **Export .toml**.
   Use a new filename in an existing directory. If you saved the TOML
   block above, select that file with **Browse** instead.

The following capture shows the same PIN fields in the earlier editor.

[![PINs and secrets scrolled to show a masked FIDO PIN, minimum length 6, Always require user verification and the filename pin.toml](../images/emulator/pin-fields.png)](../images/emulator/pin-fields.png)

Choose **Preview**. The line under the buttons is a quick
way to catch a mistake. **USB fido, ccid, otp** lists the interfaces
and **Setup fido** identifies the settings the owner will apply.

[![New key with pin.toml selected, button board and all three interfaces. Setup fido identifies the one configured applet](../images/emulator/pin-preview.png)](../images/emulator/pin-preview.png)

Give the temporary key the name `trial` and choose **Start key**.
Leave **State & build → Keep in library** off for this exercise.
If you plan to sign in again tomorrow, [save the device](library.md)
when you create it.

### In a terminal

If you started `trial` in the desktop, skip the start command. To
start it from the file instead, run these two commands.

```sh
rsk-emu profile validate pin.toml
rsk-emu start --name trial --profile pin.toml
```

Validation should return `{"valid":true}`. Starting the key also runs
the selected device code, sets the PIN and checks the configuration.
Run `rsk-emu status trial`. On this fresh key, `build.configured`
contains `"fido"`. Check [GetInfo](integrations.md#read-fido-capabilities)
for the current PIN policy or [sign in with UV](verification.md).
Stop the temporary key with `rsk-emu stop trial` when you finish.

To repeat on Picoem, use the same file with
`rsk-emu start --name trial --backend picoem --profile pin.toml`.
This gives you a new key. Register a passkey on it before signing in.

## Keep a template in the library

If you use the same profile repeatedly, import it once. These commands
use two unused names, `login` for the template and `alice` for the
device. Quote `'@login'` in PowerShell.

```sh
rsk-emu profile import pin.toml login
rsk-emu profile list
rsk-emu profile show login
rsk-emu create alice --profile '@login'
rsk-emu start alice
```

[![Import a file into the library, create Alice from that copy and reopen the saved key from its own store](../images/emulator/profile-life.svg)](../images/emulator/profile-life.svg)

| Object | What changes it |
| --- | --- |
| `pin.toml` | Edit the original in a text editor. In the desktop, **Edit a copy** saves your changes under a new name |
| `@login` | Import stores an independent copy, including inline values. `profile show login` prints the library metadata. Use **Preview** to inspect the setup |
| `alice` | The device retains changes such as a new PIN, registered passkeys and consumed retries. Starting it again reads its store |

To see this separation, stop Alice, remove just the example template,
then reopen Alice.

```sh
rsk-emu stop alice
rsk-emu profile delete login --yes
rsk-emu start alice
```

After reopening, `build.configured` can be empty because this start
applied no new settings. On the key above, GetInfo still reported
`clientPin=true`, `alwaysUv=true` and `minPinLength=6`. Stop Alice
with `rsk-emu stop alice`. To try an edited profile, create another
key with a new name.

## Reuse a profile with different values

For a shared test suite, keep the same PIN policy and give each runner
its own value. In **PINs & secrets**, check **From file** and enter
`alice_pin`. That is the **entry name**. The path goes in **Secrets**
back in the New key form.

[![From file is checked next to FIDO Client PIN. The field contains the reference alice_pin and the same two policy settings](../images/emulator/pin-ref.png)](../images/emulator/pin-ref.png)

Save the following as `shared.toml`. The PIN reference goes in the same
field as the inline value.

```toml
version = 1

[fido]
pin = { secret = "alice_pin" }
min_pin_length = 6
always_uv = true
```

Create a separate `secrets.toml` with this top-level entry.

```toml
alice_pin = "04829071"
```

On Linux and macOS, use a regular file owned by your account and run
`chmod 600 secrets.toml`. On Windows, keep it in a private directory.
Pass both files when creating the key.

```sh
rsk-emu profile validate shared.toml
rsk-emu start --name trial --profile shared.toml --secrets secrets.toml
rsk-emu stop trial
```

Validation checks the reference name. The owner looks up its value
when creating the device. If validation passes and startup says
`missing or invalid fido.pin`, check the file path, spelling of
`alice_pin` and the quotes around the value.

## Fix a field before starting

[![Saving a profile with wrong in the Chip ID field reports that identity.chip_id needs 16 hex digits](../images/emulator/bad-profile.png)](../images/emulator/bad-profile.png)

The earlier editor shown here rejected `wrong` in **Chip ID**. Clear it to
use the backend default or enter exactly 16 hexadecimal digits, such
as `0102030405060708`. See [field constraints and startup errors](reference/profile.md#distinguish-parse-errors-from-startup-errors)
for the checks that need a selected backend.
