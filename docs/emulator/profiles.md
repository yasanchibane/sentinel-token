<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Create a device profile

Use a TOML profile to give each new key the same test PIN, USB interfaces
or firmware build. Each key gets its own credentials and counters.
To reuse an existing registration, start from a [snapshot](snapshots.md).

For a first local run, [give Alice a test PIN](#give-alice-a-test-pin).
In CI, validate the file before starting the job. The same file works
with `rsk-emu start --profile FILE` and
[`--rskey-profile FILE` in pytest](sdk/pytest.md#fixture-options).

## Keep a profile in the desktop library

Open **Profiles** in the top bar. Choose **Create profile** for a blank
profile or **Edit a copy** next to a built-in template. Enter a
**Profile name** such as `trial`. The selection in **Board & USB**
determines which board and interfaces a new key will use.

<details>
<summary>Board and interfaces in the trial profile</summary>

[![Device profile named trial with RP2350-One and all three interfaces selected. Saved locally appears beside Done](../images/emulator/builder.png)](../images/emulator/builder.png)

</details>

Wait for **Saved locally**. You can also choose **Done** to finish a
pending save. To check from a terminal, run `rsk-emu profile list`.
Invalid changes leave the last saved version intact. An inline PIN,
password or seed turns autosave off. Use a
[reference](#reuse-a-profile-with-different-values) to keep those
values out of the profile.

| To do this | In **Profiles** |
| --- | --- |
| Check a profile without starting a key | Click its name to open **Review** |
| Start from a saved profile | Choose **New key** next to its name |
| Keep the name and backend in a form you already opened | In **New key → Device**, choose **Browse profiles** and then **Select** |
| Update a library entry | Choose **Edit**. Existing keys keep their state |
| Write a separate TOML file | Choose **Export**, enter an unused path and choose **Export .toml** |
| Import or remove a profile | Open **Manage library** |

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

You can export directly from the editor using **Export to**. Choose a
new file in an existing directory. Export refuses to overwrite a file.
It writes inline test values in plain text, even when the editor masks
them on screen.

## Pick an example

Choose a file and save it from its example. Run the commands in that
directory. All values here are public test data. For tests that need
different values, keep the [profile and inputs separate](#reuse-a-profile-with-different-values).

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

Use the editor or save the following as <a href="#pin-toml" data-example="pin-toml">pin.toml</a>.
Both routes produce the same settings.

<div id="pin-toml">

```toml
version = 1

[fido]
pin = "04829071"
min_pin_length = 6
always_uv = true
```

</div>

Keep the quotes. The leading zero belongs to the PIN. This key starts
with an eight-digit Client PIN and a minimum length of six. With
`always_uv` set, the key requires verification even if a site would
accept a touch alone.

### In the desktop

1. In **New key → Device**, choose **Create profile**. Keep the
   RP2350-One board and all three USB interfaces. Leave the profile
   name empty for this file-only example.
2. Open **PINs & secrets**. Enable **FIDO Client PIN**, leave
   **From file** clear and enter `04829071`. The editor masks the
   digits and shows **Autosave off**.
3. Scroll down in the credentials list. Enable **Minimum PIN length**,
   set it to **6** and check **Always require user verification**.

<details>
<summary>A masked test PIN</summary>

[![A masked FIDO Client PIN with From file clear and pin.toml as the export destination](../images/emulator/pin-fields.png)](../images/emulator/pin-fields.png)

</details>

Open **Review**. Check **Credentials** for **FIDO Client PIN**.
The last two rows should say **Minimum 6** and **Always verify**.
The warning below them reminds you that the exported file contains
the test PIN.

<details>
<summary>PIN policy on the Review screen</summary>

[![Review shows the FIDO Client PIN policy and warns that the file contains literal test values](../images/emulator/pin-preview.png)](../images/emulator/pin-preview.png)

</details>

Enter `pin.toml` in **Export to** and choose **Export .toml**.
If you already created the file from the TOML block, use the folder
beside **Device profile** in the new key form to select it instead.
Choose **Preview** in the form to check the selected profile before
starting the key.

Name the key `trial`. Leave **State & build → Keep in library** off
for a temporary key. To [keep the device](library.md) for another
session, turn it on now. Choose **Start key**.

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

<details>
<summary>A PIN read from a file</summary>

[![FIDO Client PIN uses From file and the reference alice_pin. The profile is named shared](../images/emulator/pin-ref.png)](../images/emulator/pin-ref.png)

</details>

Save the following as <a href="#shared-toml" data-example="shared-toml">shared.toml</a>. The PIN reference goes in the same
field as the inline value.

<div id="shared-toml">

```toml
version = 1

[fido]
pin = { secret = "alice_pin" }
min_pin_length = 6
always_uv = true
```

</div>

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

<details>
<summary>Chip ID validation error</summary>

[![The Board and USB tab flags wrong in Chip ID and asks for 16 hex digits](../images/emulator/bad-profile.png)](../images/emulator/bad-profile.png)

</details>

In **Board & USB**, typing `wrong` in **Chip ID** stops autosave.
The editor shows the affected TOML field, `identity.chip_id`, below
the form. Clear the field to use the backend default or enter exactly
16 hexadecimal digits, such as `0102030405060708`. Wait for
**Saved locally** before reopening the profile. Some
[checks need a selected backend](reference/profile.md#distinguish-parse-errors-from-startup-errors)
and run when you start a key.
