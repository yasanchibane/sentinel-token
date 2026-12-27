<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Find the right key in the desktop

Find the key by name in [Focus](../desktop.md). Choose the view that
fits your task. All three views follow the selected key.

<div data-cases="Choose a desktop view">

| View | Shortcut | What to do | Result |
| --- | --- | --- | --- |
| Focus | `1` | Ask the [test site](../first-key.md) to register a passkey. Check the key name and site, then choose **Press BOOT**. | The prompt clears. Check the registration on the site. |
| Workbench | `2` | Open [Events](events.md) and select the request just above **Waiting for input**. | The inspector pairs that request with its reply. You can switch keys in the sidebar. |
| Timeline | `3` | Select a marker or a USB event. Use **Previous** and **Next** to inspect the [recording](../recordings.md). | The view is read-only. Choose **Return to live** before answering a new request. |

</div>

When the desktop opens, it selects your last saved key if it is still
running, otherwise the first running key. To open a specific key
from a terminal, run `rsk-emu attach alice`. Reopening the window
leaves stopped keys stopped.

When the last key stops, **Focus** returns to the board picker.
**Workbench**, **Timeline**, shortcuts **2** and **3** and the recording
controls stay disabled until a key starts. You can still
[read a recording](../recordings.md#inspect-a-recording-in-timeline) in a browser.

With saved keys, choose **Key library** or click **0 connected**.
Select your key in **Devices** and click **Start**. With an empty
library the count only shows status.

Select a board to preview it. **New virtual key** opens the form with
that board selected. Previewing a board never starts a key or attaches USB.

<details>
<summary>Board selection before startup</summary>

[![Focus with an empty library, three board choices and New virtual key](../../images/emulator/focus-empty.png)](../../images/emulator/focus-empty.png)

</details>

Click the key name in any live view to switch keys.
The **Workbench** sidebar and the connection count in the footer
also open the key list. In **Focus**, **+N** opens the keys that do not
fit beside the active key. The count tracks USB connections. A running
key with USB disconnected still gives you access to the full menu.
**New key** opens a separate creation form.

<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../../images/emulator/focus-button-dark.webp">
  <img src="../../images/emulator/focus-button-light.webp" width="1440" height="900" loading="lazy" alt="Focus shows the BOOT button and a pending MakeCredential request.">
</picture>

<details>
<summary>Button prompt and key selectors in Focus</summary>

[![Focus shows a live button key with a pending request and two key selectors](../../images/emulator/focus-button.png)](../../images/emulator/focus-button.png)

</details>

Use **Settings** for desktop preferences. Use **Key settings** for the
selected device, including its USB interfaces, firmware and board.

| Settings tab | What it changes |
| --- | --- |
| Appearance | Window theme, interface animations, rotation inertia, event row spacing, dot grid, zoom and screen-only view |
| Controls | Keyboard shortcuts and the duration of a free button hold |
| New key defaults | Initial view, backend, button model and whether to keep new keys |
| USB/IP | **Open** the host diagnostics and connection test |
| Font licenses | Read the licenses for the bundled fonts |

<details>
<summary>Appearance settings</summary>

[![Appearance settings for the emulator window](../../images/emulator/desktop-settings.png)](../../images/emulator/desktop-settings.png)

</details>

Choose **Apply settings** to keep changes in `desktop.toml` in the
emulator data directory. **T** changes the window theme only.

To change the panel theme, tap **Settings → Display → Theme** on the
key's touchscreen. The firmware saves that choice with the key. A fresh
key starts in dark mode. The desktop and the SDK see the same RGB565
pixels.

You can also open **USB/IP diagnostics** from Workbench. Choose a
backend for a temporary connection test. Enable **Check PC/SC** to
include card discovery. Run the check on the current host. The tabs
for other operating systems show setup instructions. **Copy command**
copies the equivalent terminal command. Export-only keys can have
an external USB connection even when the host has no local client.

## Choose where the next registration will live

<details>
<summary>Board selection in a narrow window</summary>

[![New key at 940 by 660 with the three board choices and Start key visible](../../images/emulator/narrow.png)](../../images/emulator/narrow.png)

</details>

| You want to… | In **New key** | When you stop |
| --- | --- | --- |
| Try a site once | Under **State & build**, leave **Keep in library** off and **Store** empty. Choose **Start key** | The temporary key disappears |
| Sign in again tomorrow | Name the key `alice`, enable **State & build → Keep in library** and choose **Create and start** | The saved key keeps its credentials |
| Prepare a device before attaching it | Enable the same switch and choose **Create** | The new key appears stopped in **Library** |

For the [first sign-in](../first-key.md), choose **RP2350-One** and
**Native** on the **Device** tab. Leave automatic confirmation off
in **Input & USB**. The **State & build** tab has the snapshot,
storage, recording and secrets fields. Expand **Device version & build**
there to select a source or a cached build.

If creation succeeded but connection failed, open
[**Library → Devices**](../../images/emulator/library.png) and look for the
stopped key. Check the USB client, then retry **Start** on that device.
Creating a second blank key would leave your credentials on the first.

## Work with two keys

Keep the [local USB key](../first-key.md#open-a-key) named `alice`
running. Start a temporary second key from a terminal.

```sh
rsk-emu start --name observer --export-only
```

Select **Workbench**. Leave its export unattached. Ask the [local site](../first-key.md)
to register a credential on `alice`. You should now see two rows but
only one connection.

<details>
<summary>Two waiting keys in Workbench</summary>

[![Workbench with two simultaneous prompts. The button key is selected.](../../images/emulator/workspace.png)](../../images/emulator/workspace.png)

</details>

This capture uses two temporary keys named `button-lab` and `touch-lab`.
Both have pending input. In the exercise with `alice` and `observer`,
only `alice` has a consumer.

1. **Virtual keys** shows each board and its backend. The bottom of
   the sidebar shows a window for Native or a chip for Picoem.
   The footer counts USB connections across all keys.
2. **Header** shows which key receives your next action. Click
   `observer`. **Exporting** means it is waiting for a USB consumer.
   It has its own event stream.
3. Switch back to `alice`. Check the selected key and the request
   in **Events** before you [answer](input.md) below the board.
   Each key remembers its tab and selection.

If you started the extra key for this exercise, stop it with
`rsk-emu stop observer`. This leaves `alice` running.

## Find the detail you need

| Question | Where to look |
| --- | --- |
| What does the key need from me? | **Focus** and **Workbench** show the button or firmware screen. Use **Board** to return from a full tab |
| What did the browser send? | Select a row in [**Events**](events.md) above the Workbench inspector. Expand the inspector for more room |
| Which build and USB interface opened? | Open **Key settings** and follow [**Device & build**](../../images/emulator/id.png). It shows the session, interfaces, revision, features and build ID. Click a value to copy its full text. A detached export can have a port with no local reader |
| How do I keep a failure for later? | Choose [**Record**](../recordings.md) before reproducing it. Finish the recording, then use **Recordings** in the sidebar |
| Can I repeat a disconnect? | Start or cancel a reconnect series in **Tests**. Check the application after each new attachment |
| Why is input disabled? | Check **Actions** for a [controller or paused test](handoff.md). For a display, also check whether the screen is asleep |
| Where are copies and snapshots? | Open [**Library**](../library.md). Check the device ID before copying, renaming or deleting a saved key |

## Leave the key running or stop it

Closing the window leaves the owner running. Open `rsk-emu` again or
run `rsk-emu attach alice` to return to the same running key.

Open **Actions** with the **…** button in the Workbench header or
beside **Inspect events** in Focus. For a local attachment, use
**Disconnect** to simulate removal and **Connect** to attach again.
For an export-only key, disconnect and reconnect the external USB/IP
client instead.

<details>
<summary>The Actions menu on a running key</summary>

[![Connected Native key in Workbench with the actions menu open beside Restart. Stop is the last item.](../../images/emulator/connected.png)](../../images/emulator/connected.png)

</details>

On Picoem, **Actions → Enter BOOTSEL** switches USB/IP to
[PICOBOOT and mass storage](../backends.md#use-picotool-with-picoem).
**Restart** boots virtual flash from BOOTSEL or restarts the worker
when the firmware is running. After switching USB modes,
[reopen the USB handles](../connections.md#compare-a-local-detach-and-reconnect).
On a temporary key, **Actions → Restore initial state** discards your
changes and starts over.

To finish, choose **Actions → Stop**. Check the name **and** the storage
warning before confirming. This last screenshot is from a separate run
with a **temporary** `alice`. Choose **Cancel** if you still need it.

<details>
<summary>The warning before stopping a temporary key</summary>

[![Stop confirmation for temporary alice warns that its state will be deleted and offers Cancel or Stop](../../images/emulator/stop-check.png)](../../images/emulator/stop-check.png)

</details>

A saved key's dialog says its store will remain on disk. After stopping,
look under **Saved keys** for **Stopped**. Start that same device next
time to reuse its passkeys.
