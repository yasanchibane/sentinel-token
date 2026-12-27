<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Move control between a test and a person

A test can stop at a breakpoint while still holding input. Open
**Workbench → … → Actions** to check who can press the button and
who is waiting to continue.

<div data-cases="Follow the handoff">

| Event | Controller | What changes | Your next action |
| --- | --- | --- | --- |
| Claim | `#2 · python` | The SDK entered `with key.control()`. Reads work. A CLI step without the lease returns `busy`. | Inspect **Events** without taking control. Have the test leave the block. |
| Pause | `#3–4 · null` | Python yielded input and called `key.pause()`. The test waits while USB and firmware timers keep running. | Inspect the live prompt. Choose **Resume** once when you are ready. |
| Resume | `#5–8 · python → null` | Python resumed, claimed input, wrote marker **#7** and released the lease. | Find `#7` in **Events**. The script borrowed the key, so stop it yourself when finished. |

</div>

Use this interactive pause locally. In [CI](../ci.md), let the fixture
answer a specific prompt with a deadline. The SDK disables interactive
pauses when `CI` has a nonempty value.

You can inspect **Events** while the test holds input or waits. Pausing **Timeline** only
stops playback. It leaves the SDK and the input lease alone. A change
of controller cancels a touch in progress even if the request number
stays the same.

A pause **inside** `with key.control()` leaves the SDK in control.
Even after you click **Resume**, a competing write still returns
`busy` until the SDK yields. For a planned handoff, put the pause
**after** the block.

## Try it with two terminals

In terminal A, start a temporary key. This exercise uses the control
connection only. No USB client or credentials are required. Pick another
name throughout if you already have an `alice`.

```sh
rsk-emu start --name alice --export-only
```

Open `rsk-emu`, choose **Workbench** and select `alice`. Expand the
inspector to open **Events**. Leave the window open. With the
[Python SDK](../sdk/python.md) installed,
save this as <a href="#handoff-py" data-example="handoff-py">handoff.py</a> and run `python handoff.py` in terminal B.
Use an interactive shell with `CI` unset.

<div id="handoff-py">

```python
from rs_key import Emulator

with Emulator.attach(name="alice") as key:
    with key.control():
        input("Try a CLI step now, then press Enter here. ")

    key.pause(timeout=120)
    with key.control():
        print(key.status().session, key.prompt())
        print("Step", key.step())
```

</div>

### 1. Check who holds input

Leave terminal B at its first prompt. Open **Actions**. In this session
event **#2** changed `controller` from `null` to `python`. Leave
**Take control** alone for now.

<details>
<summary>Python taking control at event 2</summary>

[![Event 2 shows the Python claim, the controller change and the Take control action](../../images/emulator/input-lease.png)](../../images/emulator/input-lease.png)

</details>

In A, try a read and then a write.

```sh
rsk-emu status alice
rsk-emu step alice
```

Status works. The second command should fail with `busy` and
`input belongs to another controller`. A step marks the timeline, so it
requires permission to change the session.

### 2. Yield and resume

Close the menu and press Enter in B. Look for **Control released**
followed by **Pause**. Select the pause row and reopen **Actions**. Here `controller` is already `null` and
`control_epoch` is 2. You have 120 seconds to inspect the key.

<details>
<summary>Control release and pause events</summary>

[![Event 3 releases control before event 4 pauses the test. The Actions menu offers Resume](../../images/emulator/resume-test.png)](../../images/emulator/resume-test.png)

</details>

Choose **Actions → Resume** or run `rsk-emu resume alice` in A. Use
one of them once. In B, expect the session ID, an empty prompt on this
idle key and a step number. In the [event stream](../../images/emulator/returned.png),
**#5** resumes the test, **#6–#8** show the new claim, step and release.
Here Python printed `Step 7`. Search for `#7` to find that marker.

[![Python claims input, the CLI gets busy, Python releases and pauses, the desktop resumes and Python records a step](../../images/emulator/control-handoff.svg)](../../images/emulator/control-handoff.svg)

The script borrowed the running key. After it exits, stop the temporary
key with `rsk-emu stop alice` in A.

## When a person answers a live prompt

You can [open Actions during a prompt](../../images/emulator/handoff.png)
to inspect the screen. If you only need to look, leave the prompt
unchanged and resume. If you answer it, the prompt the test was waiting
on may already be gone.

For example, pause the Python test after a sign-in prompt appears.
Close **Actions** and choose **Deny** in the banner. The USB client
receives [CTAP `27`](events.md#after-deny) and the Python call raises
`StaleRequest`. Both results describe the same action. Discard the
old request, then read `key.status()` and `key.prompt()` again. Wait
for the application to start a new attempt before answering.

| Symptom | Next action |
| --- | --- |
| `busy` | Check **Actions** for the controller. Have it exit its control block. Python renews every 5 seconds. An unrenewed lease expires after 15 seconds |
| An abandoned client is still holding input | **Take control** revokes its lease and releases held input. Check the current prompt again before acting |
| `stale` on resume | Check the session, USB attachment, request and pause ID. A disconnect or a different pause can also invalidate the wait |
| No reply after an action | Inspect **Events** and the application before deciding what to do. Sending the same input again could answer a new request |

See [control actions](../reference/actions.md) for lease and pause
fields and [SDK input](../sdk/input.md) for binding an answer to a prompt.
