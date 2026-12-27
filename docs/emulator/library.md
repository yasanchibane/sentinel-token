<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Manage saved keys

To keep a passkey after stopping the emulator, create a **saved key**
before registering it. In **New key**, enter `alice` and enable
**State & build → Keep in library**. Choose **Create and start** to
use the key now or **Create** to leave it stopped.

<div data-cases="What should survive the test?">

| State | Command | When you stop | Use it for |
| --- | --- | --- | --- |
| Temporary | `rsk-emu start --name trial` | The key and its credentials disappear. | A [CI job](ci.md#a-reusable-shell-step) that registers its own credential on every run. |
| Saved | `rsk-emu create alice` | Start it with `rsk-emu start alice`. The next session opens the same saved state. | A local test account you need again tomorrow. Select **Keep in library** before registering. |
| Snapshot | `rsk-emu start --snapshot enrolled --name trial` | The disposable copy disappears. The [saved snapshot](snapshots.md) stays unchanged. | A sign-in test that starts with an existing registration. Keep the matching account on the server. |

</div>

[![Temporary keys lose changes at stop. Saved keys reopen by name or ID. Directory stores reopen by path.](../images/emulator/library.svg)](../images/emulator/library.svg)

## See what survives a stop

Try this in a [fresh library](#where-the-files-live). It works without
a USB driver. The two exports stay on loopback with no consumer attached.

```sh
rsk-emu create alice
rsk-emu start alice --export-only
rsk-emu status alice
rsk-emu start --name trial --export-only
rsk-emu stop alice
rsk-emu list
```

Open `rsk-emu` from the same shell. With a running key, open
**Library** from the Workbench sidebar or the connection menu in
the lower left. With only saved keys, choose **Key library** or
**0 connected** in Focus. Both take you to the saved devices.

Under **Devices**, click `alice` in the table. Check the ID below it.
The sidebar shows one saved key and one temporary key. Closing the
window leaves `trial` running.

<details>
<summary>Running and stopped keys in Library</summary>

[![Library shows alice stopped and trial exporting. Selecting alice reveals its ID and Start button.](../images/emulator/library.png)](../images/emulator/library.png)

</details>

```sh
rsk-emu stop trial
rsk-emu list
```

Only `alice` remains, with `state` set to `stopped`. You can now
[register it on a local site](snapshots.md). For browser access, start
it without `--export-only` on a host with a [USB client](overview.md#start-here).

### Which identifier should I keep?

| Value | What it identifies | When it changes |
| --- | --- | --- |
| `name` | A convenient name such as `alice` | Rename it or reuse the name after deletion |
| `id` in the saved row, `device_id` in live status | One saved device in this library | Cloning and importing allocate new IDs. Rename and restore preserve the target ID |
| `session` | The owner process you are talking to | Stop the owner and start a new one |
| `attachment` | A USB connection within that session | Reconnect the key. Reopen any [application handles](connections.md) |
| [USB serial](reference/profile.md#tell-the-identifiers-apart) | The identity seen by the host | Copies can present the same serial despite having different library IDs |

Use a saved ID in place of `alice` when a script must follow a rename.
For example, the ID from `create` also works with `start` and `status`.
A stopped key has a library row but no live `status`.

Names are case-insensitive within each of **Devices**, **Snapshots**
and **Profiles**. Use 1–32 ASCII letters, digits, hyphens or underscores.
Start with a letter or digit. The emulator reserves 32-character hex IDs
and Windows device names such as `CON`, `NUL` and `COM1` on all platforms.
A temporary session cannot take a saved device's name.

## Before updating the emulator

Stop your saved keys and keep the original emulator, the firmware you used
and a private backup of the [library](#where-the-files-live). For a single
key you can also [export a private copy](#move-state-privately). Anyone
with the archive can read its credentials.

After updating, start the key and sign in to a test account. Seeing the
profile, report or snapshot in the library only confirms that the emulator
can read its metadata. If startup reports `incompatible store or build`,
reopen the key with the [matching build](builds.md#pin-the-result).
Restoring a snapshot also requires a compatible build.

### Reopen a key with its previous build

Keep a backup before updating. For keys created with a bundled build, set
`RSK_EMU_PREVIOUS` to the absolute path of a trusted old build directory.
For Native, put the original `rsk-emu` or `rsk-emu.exe` directly in that
directory. For Picoem, keep the exact `images/button.elf` or
`images/display.elf` from that build. The current client uses the older
file only when necessary and checks it against the saved SHA-256.
A missing or mismatched file stops startup. A pinned build ID still needs
its own cache entry. The app never chooses an executable path from an archive.

```powershell
$env:RSK_EMU_PREVIOUS = "C:\Builds\previous"
rsk-emu start alice --export-only
rsk-emu stop alice
Remove-Item Env:RSK_EMU_PREVIOUS
```

On Linux or macOS run `export RSK_EMU_PREVIOUS="$HOME/builds/previous"`
before starting the app. Clear it with `unset RSK_EMU_PREVIOUS`.

## Where the files live

| Host | Default library |
| --- | --- |
| Linux | `$XDG_DATA_HOME/rsk-emu` or `~/.local/share/rsk-emu` |
| macOS | `~/Library/Application Support/rsk-emu` |
| Windows | `%LOCALAPPDATA%\rsk-emu` |

To isolate the examples, open a fresh terminal. Pick one of the
following commands and keep that terminal open. To use the desktop,
launch it from this terminal so it inherits the same setting.

**Linux and macOS**

```sh
export RSK_EMU_HOME="$(mktemp -d)"
echo "$RSK_EMU_HOME"
```

**Windows PowerShell**

```powershell
$env:RSK_EMU_HOME = Join-Path $env:TEMP ([guid]::NewGuid().ToString())
$env:RSK_EMU_HOME
```

Copy the printed absolute path to any other test terminals. Running the
setup twice creates two different libraries. `RSK_EMU_HOME` also scopes
discovery of running keys. A separate `--control` path requires
[the original endpoint](recovery.md#the-key-is-in-use).

Use a directory you own with mode `0700` on Unix. On Windows, let the
emulator create the directory and set its permissions. Closing a shell
leaves the files on disk. Keep the path private and stop the test keys
before removing a throwaway library. Use a permanent location for keys
you plan to keep.

### When your test already manages a directory

Use `--store` if the project owns the working directory. Give it a new
path in a private location. Repeat the path on every start.

```sh
rsk-emu start --name desk --store work --export-only
rsk-emu stop desk
rsk-emu start --name desk --store work --export-only
rsk-emu stop desk
```

The path `work` holds the changes. The name `desk` only locates the
running session. A second writer gets `device store in use`. The
[folder snapshot commands](snapshots.md#work-with-directories) work
on this store. The low-level `raw --store` option takes a file in
a different format.

## Copy a stopped key

A [profile](profiles.md) gives several new keys the same settings.
**Create copy** also copies the credentials and current retry counters.
To keep a fixed starting point for many tests, save a
[named snapshot](snapshots.md) instead.

With `alice` stopped, select it under **Devices**, type `spare` in
**Name** and choose **Create copy**. Or run the equivalent sequence
below, including a rename of the new key.

```sh
rsk-emu clone alice spare
rsk-emu rename spare backup
rsk-emu list
```

In the row for `backup`, compare `source_id` with the ID of `alice`.
The copy has its own `id` and `shared_identity` is true.
Changes to each store are independent.
Connect only one copy to a host at a time.

To remove the copy, select `backup`, verify the ID, tick the confirmation
box and choose **Delete selected**. The terminal equivalent is
`rsk-emu delete backup --yes`. Existing snapshots remain available.
A busy key must [release its lock](recovery.md#the-key-is-in-use) first.

## Move state privately

**A .rsk archive contains unencrypted credentials.** Use a private
directory outside your checkout and test reports. Verify the sender
separately. File hashes detect damage but cannot identify who made a copy.

1. Select the stopped `alice` in **Devices**. Enter an unused path
   such as `alice.rsk` in **File**. Tick the confirmation box and
   choose **Export private copy**.
2. On a fresh installation, run `rsk-emu import alice.rsk imported`.
   If a key is already running or saved, you can also open **Library →
   Devices**. Enter the archive path in **File** and an unused name such
   as `imported` in **Name**. Choose **Import**.
3. Select `imported` and check its ID. It has a new library ID but
   shares the original USB identity. Disconnect the original before
   testing a sign-in with the copy.

<details>
<summary>Export confirmation for alice.rsk</summary>

[![The export warning and confirmation for alice.rsk on a stopped key](../images/emulator/export-key.png)](../images/emulator/export-key.png)

</details>

<details>
<summary>Importing alice.rsk under a new name</summary>

[![The File field contains alice.rsk. Entering imported in Name enables Import](../images/emulator/import-key.png)](../images/emulator/import-key.png)

</details>

```sh
rsk-emu export alice --output alice.rsk
rsk-emu import alice.rsk imported
rsk-emu list
```

For a snapshot named `enrolled`, use `--snapshot` on export. Import
reads the object type from the archive. Look under **Snapshots** for
the resulting entry.

```sh
rsk-emu export enrolled --snapshot --output enrolled.rsk
rsk-emu import enrolled.rsk baseline
rsk-emu snapshot show baseline
```

The archive carries device files and build metadata. Bring the
[matching build](builds.md#pin-the-result) separately. Native checks
the worker binary and Picoem checks the firmware ELF. Even two Native
builds on the same Mac can give `incompatible artifact`. If import fails,
keep the original and the archive until you can use the matching build.
