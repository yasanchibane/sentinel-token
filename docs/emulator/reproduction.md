<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Reproduce a failed sign-in

Reproduce a failure on a separate key. Each attempt makes a fresh
request and saves a new recording. Repeat the refusal, then change
only your answer and check whether the site signs you in.

<div data-session="repeat"></div>

For the local exercise, [record one marker](recordings.md#record-a-marker-without-usb)
first. To automate both runs, [save the Python script](#run-the-whole-example-from-python).

| Tool | Question it answers |
| --- | --- |
| `reproduce --check-only` | Can this machine prepare the recorded configuration? What observations should I expect? |
| `reproduce` | Which new key and recording belong to this repeat? |
| `follow` | Does this running key produce the expected sequence of selected observations? |
| `compare` | Where do the saved timelines first differ on the fields the comparison checks? |
| Your application | Did the login actually succeed? |

## Repeat the marker without USB

Use the [one-marker recording](recordings.md#record-a-marker-without-usb)
in `first`. Work in the same directory. Check the plan before starting
anything.

```sh
rsk-emu reproduce first --export-only --check-only
```

Look for `started:false`, `mode:"configuration"` and a single
`{"event":"step"}` under `steps`. Keep `--export-only` on both
commands. Omitting it requests a local USB connection and fails with
`different host attachment policy`.

```sh
rsk-emu reproduce first --export-only --name copy --record second
rsk-emu step copy
rsk-emu follow first --name copy --timeout 5
rsk-emu stop copy
rsk-emu compare first second
```

The guide reads from the beginning of the new owner's history. The
marker is already there, so `follow` returns `matched:1`. Skip the
marker to see a timeout. The copy stays alive. You can mark the step
and run `follow` again while the history still fits.

Expect `full_history:true`, `different_events:0` and
`first_difference:null`. The repeat's `source_session` points to the
original. Each temporary key uses its own session ID as
`build.device_id`, so `configuration_changes` includes `"build"`.
Inspect both reports. In this example, only that ID should differ
inside `build`.

### Run the whole example from Python

Save the following as <a href="#check-replay-py" data-example="check-replay-py">check_replay.py</a> and run it with
`rsk-emu` on `PATH`. It uses only Python 3 and the CLI. On Windows,
use `python` in place of `python3`. Each command needs a new directory.

<details id="check-replay-py">
<summary><code>check_replay.py</code> — record a step and compare two sessions</summary>

```python
"""Record a marker, repeat it on a fresh key and compare both finished traces."""

import argparse
from contextlib import contextmanager
import json
import os
from pathlib import Path
import subprocess


def check(directory, backend):
    directory.mkdir(mode=0o700)
    env = dict(os.environ, RSK_EMU_HOME=str(directory / "library"))

    def run(*args):
        data = subprocess.check_output(["rsk-emu", *args], env=env)
        return json.loads(data)

    @contextmanager
    def recording(output, *command):
        # A background owner can inherit a captured pipe on Windows.
        subprocess.run(["rsk-emu", *command, "--name", "demo", "--export-only",
                        "--record", output], env=env, stdout=subprocess.DEVNULL, check=True)
        try:
            yield
        finally:
            run("stop", "demo")

    first, second = directory / "original", directory / "repeat"
    with recording(first, "start", "--backend", backend):
        run("step", "demo")
    source = run("show-report", first)
    if not source["complete"] or source["truncated"]:
        raise RuntimeError("Incomplete original recording")

    plan = run("reproduce", first, "--export-only", "--check-only")
    if plan["started"] or plan["steps"] != [{"event": "step"}]:
        raise RuntimeError("Expected a single marker")
    with recording(second, "reproduce", first):
        run("step", "demo")
        guide = run("follow", first, "--name", "demo", "--timeout", "5")
        if guide["matched"] != 1:
            raise RuntimeError("Missing marker")

    repeat = run("show-report", second)
    diff = run("compare", first, second)
    if repeat["source_session"] != source["session"] or repeat["session"] == source["session"]:
        raise RuntimeError("Wrong reproduction session")
    if not diff["full_history"] or diff["different_events"] or diff["first_difference"] is not None:
        raise RuntimeError("Incomplete history or different events")
    if diff["configuration_changes"] != ["build"]:
        raise RuntimeError("Unexpected configuration change")
    expected = dict(source["build"])
    if expected["device_id"] != source["session"]:
        raise RuntimeError("Expected a temporary key")
    expected["device_id"] = repeat["session"]
    if repeat["build"] != expected:
        raise RuntimeError("Build changed beyond the temporary device ID")
    print(f"{backend}: matched 1 marker, no event differences")
    print("Inspect both runs in", directory)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("directory", type=Path, help="new directory for both recordings")
    parser.add_argument("--backend", choices=["native", "picoem"], default="native")
    args = parser.parse_args()
    check(args.directory, args.backend)
```

</details>

```sh
python3 check_replay.py demo-native
python3 check_replay.py demo-picoem --backend picoem
```

The script checks the plan, creates the marker itself, verifies the
session link and compares the recordings. It stops both keys and keeps
the files. Try `rsk-emu show-trace demo-native/repeat` to inspect one.
The parent `demo-native` contains two runs, so it is ambiguous.

## Prepare a registered key

A passkey login needs the credential on the key and its matching public
key at the relying party. The report contains neither the private device
state nor the server database. Prepare both **before** the failure.

[![Keep the registered account and a private copy of the enrolled key. From that same starting point deny twice and then confirm.](../images/emulator/retry.svg)](../images/emulator/retry.svg)

Use a fresh private directory and a working local USB connection.
Save [usb.toml](reference/profile.md#expose-only-fido) there. This profile exposes FIDO
alone, which keeps background smart card traffic out of the comparison.
Use Native with manual input for this exercise. Its button prompt
supports both `deny` and `touch`.

1. [Start the sample site](first-key.md#start-the-sample-site) in
   its own terminal. Keep it running throughout. Restarting this server
   or choosing **Reset** clears its in-memory registration.
2. In the private directory, start the enrollment key.

```sh
rsk-emu start --name alice --store enrolled --profile usb.toml
```

3. Click **Register**. Select the USB security key. When the request
   arrives, run `rsk-emu touch alice`. Wait for **Registered**. Leave
   Alice signed out.
4. Stop the owner to release the store, then copy its starting state.

```sh
rsk-emu stop alice
rsk-emu snapshot seed --store enrolled
```

`seed` is a private **directory** snapshot. Keep it unchanged.
`--restore seed` starts a disposable copy. The
[separate library commands](snapshots.md) use named snapshots.
A fresh key made from the same TOML would have the same policy but a
different set of credentials.

## Record the refusal

Start recording at boot. Mark the application step immediately before
triggering the login.

```sh
rsk-emu start --name trial --restore seed --record original
rsk-emu step trial
```

Click **Sign in**, choose the USB key and wait for a presence request.

```sh
rsk-emu prompt trial
rsk-emu deny trial
```

If the browser offers another key, dismiss the chooser and use **Cancel**
on the site. Check that Alice remains **registered** and **signed out**.
Then finish the recording.

```sh
rsk-emu stop trial
rsk-emu show-report original
rsk-emu show-trace original
```

To review the recording without a running key, open its `index.html`.
For the desktop Timeline, start a temporary key with
`rsk-emu start --name review --export-only`. Open the desktop in the
same account, then choose **Timeline → Open recording**. Enter
the path to `original` or select its `report.json` or `trace.zip`.
Choose **Open**. In the read-only Timeline, type `denied` into
**Find event**. Select **Denied** under **Events**. In **Event details**,
`waiting` changed from true to false and the pending request cleared.

<details>
<summary>Denied request at event 19</summary>

[![Event 19 shows Denied with the cancelled request. The next GetAssertion row shows status 27.](../images/emulator/refusal.png)](../images/emulator/refusal.png)

</details>

Select **FIDO · GetAssertion · 27** to see what the client received.
For the matching request, clear the filter and open **CTAPHID log**.
A successful preliminary exchange can precede the request that needs
confirmation. Stop the temporary key with `rsk-emu stop review`.

In the HTML report, filter for `usb-response`
and check `request_seq` and `status_code`. In this separate capture,
reply 19 answers request 15 with hexadecimal status `27` (Operation
denied). Use the [request and reply](reference/events.md#read-a-sign-in)
from your own run. Different clients can issue extra requests.

<details>
<summary>The reply to request 15</summary>

[![The sixth USB response has request_seq 15, status 27 and result Operation denied.](../images/emulator/rejected-reply.png)](../images/emulator/rejected-reply.png)

</details>

## Guide a second attempt

Use two terminals in the private directory. In **terminal A**, check
the plan. It should have `mode:"snapshot"` and `started:false`.

```sh
rsk-emu reproduce original --restore seed --check-only
```

These were the four entries in `steps` for the refusal.

```json
[
  {"event":"connected"},
  {"event":"step"},
  {"event":"prompt","kind":"presence","purpose":"button"},
  {"event":"denied"}
]
```

Still in **A**, start the copy and watch it. Give the guide the original
recording and the new key's name.

```sh
rsk-emu reproduce original --restore seed --name trial --record same
rsk-emu follow original --name trial
```

The launch normally accounts for `connected`. You can leave the
device connected even if the first hint mentions `connect`. Start
`follow` promptly. It reads from cursor zero and the live owner retains
[128 recent events](reference/events.md#advance-a-cursor-without-skipping-rows).
The default timeout is 90 seconds **per expected observation**.

In **terminal B**, run `rsk-emu step trial`. Click **Sign in** again.
Inspect the prompt and answer this new request.

```sh
rsk-emu prompt trial
rsk-emu deny trial
```

Check **signed out** on the site and `matched:4` in **A**. The guide
has finished. The owner is still running. In **B**, stop it before
comparing the two complete runs.

```sh
rsk-emu stop trial
rsk-emu compare original same
```

We also verified the positive path on Picoem. Use `--backend picoem`
when enrolling and starting the original. Use `touch` for both attempts.
`reproduce` reads the backend from the recording. A manual Picoem button
prompt offers `touch` only.

## Inspect a real mismatch

Change only the last answer. In **A**, start another copy from `seed`.

```sh
rsk-emu reproduce original --restore seed --name trial --record changed
rsk-emu follow original --name trial
```

In **B**, run `rsk-emu step trial`. Click **Sign in**. This time,
run `rsk-emu touch trial` when the prompt appears. Check for
**Signature verified**. Our guide exited nonzero with this diagnostic.

```text
rsk-emu: step 4: expected {"event":"denied"}, observed {"event":"confirmed"}
```

In **B** finish the recording and inspect the comparison.

```sh
rsk-emu stop trial
rsk-emu compare original changed
```

Open `changed` in Timeline. Search for `confirmed` and select the
decision. The two desktop captures use a Python FIDO client with
the sample server logic on Native over USB/IP.

<details>
<summary>Confirmation in the second attempt</summary>

[![Searching the approved repeat for confirmed shows the changed decision at event 19.](../images/emulator/difference.png)](../images/emulator/difference.png)

</details>

| Check in this run | Same refusal | Changed to approval |
| --- | --- | --- |
| Live guide | 4 observations matched | Stopped on observation 4 |
| `configuration_changes` | `["build"]` | `["build"]` |
| `first_difference` | `null` | `19` |
| `different_events` | `0` | `1` |
| `GetAssertion` status (hex) | `27` | `00` |
| Application | Signed out | Signature verified, signed in |

<a id="why-four-observations-and-22-rows-can-both-be-right"></a>

### Why four observations can cover a longer recording

- `follow` watches selected events in order. It checks prompt kind and
  purpose, input action, button edges and decisions. It skips USB
  exchanges and a final disconnect caused by teardown. It stops once
  the plan matches or a step fails.
- `compare` compares rows at the same **zero-based index**. It checks
  `event`, `action`, `purpose`, `iteration`, `usb` and `down`. An extra
  probe can shift all later rows. Index 19 means row 20 in the unfiltered
  viewer. Its event sequence was also 19 here, but sequences and array
  indices can differ.
- In this run the response changed too. `status_code` is outside that
  field list, so only the decision counted as a difference. Inspect the
  actual response and the server result. A successful `compare` exit
  means the comparison ran. Read the JSON for the outcome.

Check `full_history` and `configuration_changes` before comparing timing
samples. A partial recording cannot establish that the runs matched.

## Generate a starting point for a test

```sh
rsk-emu codegen original --language cli
rsk-emu codegen original --language python
rsk-emu codegen original --language type-script
```

| Target | Suggestion printed for this refusal |
| --- | --- |
| CLI | `rsk-emu deny` |
| Python | `key.deny(key.wait_for_touch())` |
| TypeScript | `await key.presence().deny()` |

Review each suggestion. Supply the device or key name, marker, client
operation, any test PIN and the assertion about the server's result.
The generated lines cannot recover an application action from USB traffic.
Avoid piping them straight into a shell.

## When the repeat will not start or match

| Symptom | What to check |
| --- | --- |
| `select one recording directory` | Use the exact run directory, `report.json` or `trace.zip` |
| `supply the original --restore snapshot separately` | Locate the original private directory baseline. A trace contains observations only |
| `different platform` or `different transport` | Match host OS and architecture, USB/IP or usbredir, and the host attachment policy |
| `different build` | Check the recorded build ID, board, features, input mode, delay and interface selection. Supply the original `--image` for a custom ELF or the required profile for a configured key |
| `legacy trace is view-only` | Inspect the old report with `show-trace`. Reproduction requires version 2. Use a matching viewer for unknown versions |
| `wrong reproduction session` or `use reproduce first` | Keep the repeat recording active. Point `follow` at the original and the owner created by `reproduce` |
| Timeout or lost cursor | Inspect the running copy. Check whether you marked the step and triggered the application. For lost history, stop the copy and repeat in a fresh directory |
| Incomplete or truncated history | Inspect [the recording flags](recordings.md#decide-whether-the-evidence-is-usable). A successful configuration check alone cannot establish that `follow` has a usable history |

`reproduce` creates a recording under `artifacts` if you omit `--record`.
It rejects `--store`. Keep the enrollment and the original recordings
until you finish the investigation. Then stop the local server and
remove your disposable test data.
