<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Follow a request through Events

A single sign-in can produce several `GetAssertion` calls. Find the
one that asked for a touch and follow it to its reply. A successful
response from an earlier check can look like a successful sign-in.

<div data-cases="Inspect a sign-in on demo.example">

| Event | USB exchange | Key state | Next check |
| --- | --- | --- | --- |
| Waiting | `#12 GetAssertion` | Prompt **2** is waiting for input. USB request **#12** has no response yet. | Check the site and choose **Deny** on the live key. [See the pending request](#while-the-key-waits). |
| Denied | `#16 → #12 · 27` | Event **#15** cleared the prompt. Status `27` records the refusal. | Confirm the account is signed out. Start a new sign-in. [Inspect the refusal](#after-deny). |
| Retry | `#21 → #17 · 00` | The retry got its own request. **User present** is true. **User verified** is false. | [Check the reply](#after-confirm) and the site’s signature check. A site that requires verification can reject this response. |

</div>

In **Timeline**, select a marker or a row for a read-only view.
**Reconstructed** redraws the selected screen with the firmware renderer.
It can show onboarding, recognized tabs and confirmation prompts. A
confirmation shows **Details hidden** in place of private text. The fill
level of a hold is available only on the live screen.

**Event view** summarizes the selected event when the recording cannot
identify a screen. A press alone does not say where you tapped. These
labels also apply during [playback](../recordings.md). **Live display**
shows the current LCD.

Use **CTAPHID log** (**CTAPHID** in a narrow pane), **CCID** or
**OTP HID** to step through one protocol. The other lanes stay in
view. Select an event on another lane to return to the full log.
The applet menu lists applications seen in this session. A filter
can hide one side of an exchange. **Clear** restores the whole stream.
The inspector keeps a selection per key. A live session retains the
last 512 events. If the selection leaves that window, choose a row
or click **Navigate → Latest**. Use **Return to live** to answer a request.

<details>
<summary>Sources in Timeline</summary>

[![Live Timeline showing USB/IP, CTAPHID, CCID, OTP HID, input and session activity](../../images/emulator/timeline.png)](../../images/emulator/timeline.png)

</details>

## Follow a refusal and a retry

Register a passkey on the [local site](../first-key.md) with a Native
button key and manual confirmation. In **Workbench**, expand the
inspector to open **Events**. Start a sign-in and leave the prompt open.

1. Find **FIDO · GetAssertion** in the event stream. Search for
   `GetAssertion` if the list is busy. A browser can check for
   credentials before asking for a touch, so look just above
   **Waiting for input**.
2. Select the request. Under **Details**, check the relying party
   and note the request number. Use the site and numbers from your
   own session. The examples below use a test client for `demo.example`.
3. Choose **Deny** in the banner. Select the **GetAssertion · 27**
   reply and compare its request number with the one you noted.
4. Start another sign-in. Check the site, then choose **Press BOOT**.
   Clear any search filter and choose **Latest** to see the new reply.

### While the key waits

<details>
<summary>Request 12 waiting for input</summary>

[![Request 2 is waiting for input. USB request 12 names demo.example and has no response yet](../../images/emulator/request-wait.png)](../../images/emulator/request-wait.png)

</details>

The banner follows the live key. The inspector follows your selection.
Here **Request 2** is the prompt waiting for a person. **Request #12**
in the inspector is the USB message that caused the prompt. Search
for `#12` to find the command and its reply.

**No response captured** is expected while the key waits. The
**Before** and **After** columns describe the selected event. Select
**Waiting for input** to see when `waiting` changed to `true`.

### After Deny

<details>
<summary>Response 16 after denial</summary>

[![Response 16 points to request 12 and contains one status byte, 27 Operation denied](../../images/emulator/request-denied.png)](../../images/emulator/request-denied.png)

</details>

**Response #16 → request #12** links the refusal to the sign-in.
The one-byte reply `27` means **Operation denied**. To see the action
that caused it, clear any filters and choose **Previous error** at
the bottom of the stream. A CTAPHID filter hides the input event.

<details>
<summary>Cleared request at event 15</summary>

[![Event 15 shows the request being cleared and waiting changing from true to false](../../images/emulator/previous-error.png)](../../images/emulator/previous-error.png)

</details>

Event **#15** cleared the prompt. If you also see **pause** or
**resume**, check whether [another client has control](handoff.md#when-a-person-answers-a-live-prompt).

### After Confirm

<details>
<summary>Response 21 after retry</summary>

[![Response 21 points to request 17. User present is true and User verified is false](../../images/emulator/request-retry.png)](../../images/emulator/request-retry.png)

</details>

The retry has its own request **#17**. The key recorded **Confirmed**
and returned **#21** with status `00`. **User present** is true because
you pressed BOOT. **User verified** is false. If the site requires
verification, [check the signed flags at the server](../verification.md).

The diagram follows another session on `localhost`. Read each column
from top to bottom. Follow the dashed arrow to find the request for
each reply. A successful response leaves the site to verify the signature.

[![On localhost, request 51 is denied and retry 66 succeeds. Each response points to its own request](../../images/emulator/event-outcomes.svg)](../../images/emulator/event-outcomes.svg)

## Read the two panes

**Event stream** on the left shows the filtered history. **Event
inspector** on the right can still show a paired request or response
outside that filter if the window has retained it.

| To find | What to do |
| --- | --- |
| One operation | Search for a domain, applet, operation or status such as `localhost`, `PIV`, `GetInfo` or `6A82`. Text search ignores case |
| A reply separated from its request | Type `#` and the request's sequence number. The search also checks `request_seq` and `origin_seq` |
| A change in device state | Select a row to stop following live events. Compare **Before** with **After**. Step through matches with the slider, **Previous** or **Next** |
| A refusal or loss of USB | Clear both filters and use **‹ !** or **! ›**. They find `denied`, `cancelled`, `timeout`, `usb-lost` and names ending in `failed`. Search for protocol errors by status code |
| The current exchange | Choose **Latest** to follow the newest match. Use **Clear** to remove the search text and category |

## Read a response in hex

Open [**Raw · hex** on a request](../../images/emulator/assertion.png)
to see the reassembled command. Expand **Response · hex** for the reply.

<details>
<summary>Masked bytes for the matched reply</summary>

[![Response 21 for request 17 starts with 90 00. The remaining bytes are masked](../../images/emulator/pair-response.png)](../../images/emulator/pair-response.png)

</details>

In this reply, `90` identifies CTAPHID CBOR and `00` means CTAP
success. A [card reply](exchanges.md#ccid-and-card-applications)
can **end** in the same two bytes with a different meaning.

**Copy hex** copies the displayed text, including `**` where the
inspector masked bytes. You cannot reconstruct the original message
from that text. **Copy JSON** copies the selected event. Check both
for domains and other identifying details before sharing them.

## When the answer is missing

1. Clear the filters. Check the key, session and attachment. A
   keepalive indicates progress. The final reply can arrive later.
2. Look for a cancellation, unplug, worker failure or gap in the
   [event sequence](../reference/events.md). The live window retains
   up to 512 rows. For a long run, [start a recording](../recordings.md)
   before trying again.
3. Compare the client log with **Elapsed** in the event stream.
   A reply's `elapsed_us` includes time until the host reads it. That
   interval can include a person deciding whether to approve.

If the key replied successfully but the page still rejected the
sign-in, look at the browser and server logs. The key cannot see the
server's final decision.
