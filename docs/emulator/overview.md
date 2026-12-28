<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# RS-Key Emulator

RS-Key Emulator runs a virtual security key on your computer. Use a test
account. Anyone who copies the key’s state can use its credentials.

- **Try a sign-in now.** Open the [WebAuthn Playground](https://demo.rskey.dev/).
  Create a test passkey and approve a sign-in on the virtual touchscreen.
- **Test a display build.** [Load your own UF2 in a browser](web.md).
  Only the test site in that tab can use the key.
- **Connect your app.** [Start a desktop key](desktop.md) on Linux, macOS
  or Windows. Your browser, SSH client or test suite sees a USB device.
  Inspect requests in the window or answer them from the [CLI](cli.md)
  or [SDKs](#automation-and-sdks).

## Start here

<a id="set-up-the-workstation-once"></a>**[Linux](install/linux.md) · [macOS](install/macos.md) · <a id="windows-folder"></a>[Windows](install/windows.md)** · <a id="install-from-a-checkout-on-linux-or-macos"></a><a id="build-a-linux-archive-without-nix"></a>[Build from source](install/source.md)

Download a [release package](https://github.com/RS-Key/rsk-emu/releases)
or build [rsk-emu from source](https://github.com/RS-Key/rsk-emu).
Install the USB/IP client for your OS to connect other apps.

Already installed? [Try the terminal](cli/first-key.md) without a driver,
[register a passkey in the desktop](first-key.md) or [run an existing test](existing-tests.md).

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/emulator/focus-button-dark.webp">
  <img src="../images/emulator/focus-button-light.webp" width="1440" height="900" loading="lazy" alt="Focus shows the BOOT button and a pending MakeCredential request.">
</picture>

In **Focus**, check the key name and choose **Inspect request**. Choose
**Press BOOT** to approve or **Deny** to test a refusal. If [two keys
are waiting](desktop/workspace.md#work-with-two-keys), only the selected
key receives your input.

If the worker stops, select **Inspect events** to see the last request.
Choose **Key actions (…) → Restart** to bring the key back. Dismissing
the message leaves the key unavailable.

## What can you test?

- <a id="related-tasks"></a>[Run an existing test](existing-tests.md) from your own checkout.
  Select the virtual key's HID path or smart card reader.
- [Inspect an exchange](desktop/events.md). Match a request to its reply,
  read the decoded fields and expand the masked hex view.
- [Automate input](#automation-and-sdks). Approve one request, reject the
  next or [operate the touchscreen](desktop/input.md).
- [Create a profile](profiles.md) with a test PIN, USB identity and the
  interfaces your application expects.
- [Reproduce a failure](reproduction.md). Start each attempt from the same
  [snapshot](snapshots.md) and compare the two recordings.
- [Run tests in CI](ci.md). Start a key for the job and keep a diagnostic
  trace when a test fails.
- [Test a firmware change](builds.md). Select a revision and Cargo features,
  build a local checkout or supply your own firmware ELF.

## How it works

The operating system connects to the emulator over USB/IP on the same
machine. Your application opens the resulting USB device. The desktop,
CLI and SDKs send input and read events over a separate local connection.

[![Applications use the operating system's USB interfaces. The desktop, CLI and SDKs reach the same key through the Control API.](../images/emulator.svg)](../images/emulator.svg)

For example, the browser sends a registration request over USB. Your
Python test presses the button through the Control API. The browser
receives the key's reply over USB and passes it to the site for verification.

<a id="how-the-parts-fit-together"></a>[Follow a sign-in through the emulator](architecture.md)
or [connect a key to an existing VM](external-usb.md).

## Interfaces and protocols

| Interface or transport | What you can test |
| --- | --- |
| FIDO HID | WebAuthn in a browser, FIDO2 clients using CTAP2, and U2F |
| CCID via PC/SC | PIV, OpenPGP, OATH and device management commands |
| OTP HID | OTP configuration and feature reports |
| USB/IP | Local attachment on Linux, macOS or Windows |
| usbredir | USB attachment to a QEMU guest from a Unix host |

[Try HID and PC/SC commands](integrations.md) or
[check which combinations have been tested](compatibility.md).

## Two emulation backends

| Backend | Runs | Use it for |
| --- | --- | --- |
| Native | Rust applets on your CPU | Fast local tests and CI |
| Picoem | Firmware on an emulated RP2350 | Testing boot, USB and board behavior |

Start with **Native** and the default button. **Picoem** also models the
processor and peripherals, so expect longer runs. On Picoem,
[check how the firmware handles a button press](backends.md#check-a-button-build-before-testing-refusal)
before testing refusal or timeout.

Both engines support a touchscreen, profiles and snapshots.
Keep a separate snapshot for each backend.

## Your first virtual key

Use a disposable account and disconnect physical security keys for this
exercise. Choose **one** way to start a temporary key.

<a id="try-a-key-from-the-desktop"></a>**From the desktop**

1. Run `rsk-emu` and open **Settings → USB/IP → Open**.
2. Select **New virtual key** in Focus, or **New key** on the toolbar. In **Device**, name the key `alice` and choose
   **RP2350-One** and **Native**.
3. Leave **Keep in library** off under **State & build**. In **Input & USB**,
   turn off **Confirm presence automatically** and **Export only (USB/IP)**.
4. Click **Start key**. In **Focus**, wait for **Connected** and
   **Ready for requests**.

[Explore the desktop workspace](desktop/workspace.md) to see where
prompts and replies appear.

<a id="work-in-a-terminal"></a>**From a terminal**

Run `rsk-emu doctor` and look for `"host":true`. If it is false, read
`diagnosis` and finish the USB setup for your OS. You can also
[test a temporary connection](connections.md#test-usb-before-starting-a-key).
Then start a key with an unused name.

```sh
rsk-emu start --name alice
rsk-emu status alice
```

Look for `"ready":true` and a value for `hid`. If either is missing,
[check the connection](troubleshooting.md). On Linux, follow the
[USB permission instructions](install/linux.md) if attachment requires
`--sudo-usbip`.

<a id="first-connection"></a>**Try a registration**

[Open the local test site](first-key.md#start-the-sample-site) and keep
the key you just started. Click **Register**. Confirm in the window or
run `rsk-emu touch alice` for the terminal key. Click **Sign in** and
confirm again. Look for **Signature verified** on the site.

To try the SDK examples, **sign out** on the site and leave the terminal
key running. Otherwise choose **Workbench → … → Stop** or run
`rsk-emu stop alice`. Stopping a temporary key deletes its credentials.

| What do you want to keep? | What to use |
| --- | --- |
| The same key and its registrations after a stop | Enable [Keep in library](library.md) before creating it. Start that saved key again from **Library** |
| The settings for another new key | Use a [device profile](profiles.md). It can initialize a key but cannot restore a previous registration |
| A copy of the key at a particular point | Take a [snapshot](snapshots.md) before the operation you want to repeat |
| Evidence of what happened | Open a [recording](recordings.md) in Timeline. Playback is read-only |

## Automation and SDKs

[Choose a CI job](ci.md) for your runner or [run an existing test](existing-tests.md).
For a first run without a driver, [mark a point in the event log](cli/first-key.md).
Use an SDK when the test itself must decide which request to answer.

Install the [Python SDK](sdk/python.md) or [TypeScript SDK](sdk/node.md).
Both projects publish their examples and source on GitHub
([Python](https://github.com/RS-Key/python-rs-key-sdk),
[TypeScript](https://github.com/RS-Key/typescript-rs-key-sdk)).

Use the terminal key `alice` in an isolated test session. Each example
approves the first presence prompt it sees. Run **one** example, then
click **Sign in** on the local site within 30 seconds. If you have not
registered yet, click **Register** instead.

**Python** · Save as <a href="#touch-py" data-example="touch-py">touch.py</a> and run `python touch.py`.

<div id="touch-py">

```python
from rs_key import Emulator

with Emulator.attach(name="alice") as key:
    key.presence().touch(timeout=30)
```

</div>

**TypeScript** · Save as <a href="#touch-mts" data-example="touch-mts">touch.mts</a> and run `node touch.mts` with Node.js 24.

<div id="touch-mts">

```ts
import { Emulator } from "@rs-key/sdk"

const session = await Emulator.attach({
  name: "alice"
})
try {
  await session.device.presence().touch({
    timeout: 30_000
  })
} finally {
  await session.close()
}
```

</div>

The timeout is in seconds in Python and milliseconds in TypeScript.
Both examples leave the key running. Check the result on the site,
then run `rsk-emu stop alice`. For a test that starts and stops its own
key, see [SDK sessions](sdk.md), [pytest](sdk/pytest.md) or
[Playwright](sdk/playwright.md). You can also [use the CLI](control.md)
from a shell script.

## Requirements and limitations

Local attachment needs **usbip** and **vhci_hcd** on Linux,
**MacUSBIP** on macOS, or **usbip-win2** and its signed driver on
Windows 11 x64. Without a local driver you can [export the key](external-usb.md)
for another USB consumer. Applications on the host will not see that export
until a local client imports it.

**Keep device files private.** Stores and snapshots can contain working
credentials. Use test accounts and synthetic PINs. Keep these files out
of CI artifacts. An emulator run cannot establish physical tamper resistance
or timing on real hardware. [Read the limitations](limits.md).
