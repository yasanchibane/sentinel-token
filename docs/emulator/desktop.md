<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# The desktop emulator

Watch your application ask for a passkey in **Focus**. Press a virtual
button or hold the touchscreen to approve. Open **Workbench** to see
what the application sent and how the key replied.

<div data-focus-preview>
<figure>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/emulator/focus-button-dark.webp">
  <img src="../images/emulator/focus-button-light.webp" width="1440" height="900" alt="Focus on a Native button key waiting for registration. Press BOOT and Deny are below the board.">
</picture>
<figcaption>Choose <strong>Inspect request</strong> to check the registration. Use <strong>Press BOOT</strong> or <strong>Deny</strong> below the board.</figcaption>
</figure>
<figure>
<picture>
  <source media="(prefers-color-scheme: dark)" srcset="../images/emulator/focus-screen-dark.webp">
  <img src="../images/emulator/focus-screen-light.webp" width="1440" height="900" alt="Focus on a Touch LCD showing a sign-in request for localhost. Deny and Hold to approve are on the display.">
</picture>
<figcaption>Check the site on the display. Keep your finger on <strong>Hold to approve</strong> until the key confirms, or tap <strong>Deny</strong>.</figcaption>
</figure>
</div>

[Register and sign in with a button key](first-key.md) or
[try the touchscreen](desktop/input.md#touchscreen).

## Start with one key

[Install the desktop and USB client](overview.md#start-here). Launch
**RS-Key Emulator** or run `rsk-emu` without arguments.

1. Choose **New virtual key** in Focus. Name your key `alice`.
2. Select **RP2350-One** and **Native**. Leave automatic confirmation
   and **Export only** off so your browser can ask you for a touch.
3. Choose **Start key**. Wait for **Connected** and **Ready for requests**.
   If the USB client is unavailable, [check the connection](connections.md).

Already started `alice` from the [CLI](cli.md)? Run `rsk-emu attach alice`
to open it in the desktop. Both interfaces control the same key.

## Follow one request

| View | What to look for |
| --- | --- |
| [Focus](desktop/input.md) | Check the selected key, site and pending action before answering. |
| [Workbench](desktop/events.md) | Match `MakeCredential` for registration or `GetAssertion` for sign-in to its response. |
| [Timeline](recordings.md) | Review the order of events after a failure. A recorded prompt is read-only. |

When you finish, [stop the key](desktop/workspace.md#leave-the-key-running-or-stop-it).
Closing the window can leave the key running. To reuse a registration,
choose [Keep in library](library.md) when you create the key.

## Work with a test

[Repeat the browser exercise in Playwright](sdk/playwright.md). Each
test step writes a marker. If a job fails, [match its session](ci/reports.md)
and [inspect the saved trace](recordings.md#inspect-a-recording-in-timeline)
before you start a new key.

[Run your own application](existing-tests.md) and watch its traffic in
Workbench. If a test controls input, [pause it and take over](desktop/handoff.md)
to try a different answer. [Save a snapshot](snapshots.md) to start the
next run with the same credentials.
