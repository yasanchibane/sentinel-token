<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Your first key in the terminal

Start a temporary key and find your first event in the log. You can
try this here without a USB driver or a board.

<div data-session="practice"></div>

## Run it on your computer

[Install `rsk-emu`](../overview.md#start-here) and open a terminal.
Run `rsk-emu --version` to check that your shell can find it.
Run `rsk-emu list`. If a key named `alice` already exists, pick a different
name for this exercise.

### Start a temporary key

```sh
rsk-emu start --name alice --export-only
rsk-emu status alice
```

The first command starts a background process and returns control to
your shell. The second asks that process what the key can do.

| Field | Expected value | What it tells you |
| --- | --- | --- |
| `state` | `"exported"` | The key is waiting for a USB/IP client on this computer. |
| `listening` | `true` | A client can connect to the export. |
| `host` | `false` | The emulator leaves USB attachment to an external client. |
| `ready` | `false` | Your browser cannot use this key through the local OS. |

With `--export-only`, that combination is expected. To use the key in a
browser, [start a new session with local USB](#try-a-browser).

### Check for input

```sh
rsk-emu prompt alice
```

Expect `null`. Nothing has asked the key for a touch. When an application
does need your input, [the prompt](../control.md#answer-a-browser-request)
lists the actions you can take.

### Find your marker

```sh
rsk-emu step alice
rsk-emu events alice --after 0
```

On a fresh Native key, `step` prints `{"step":2}`. Look for an event
with `"event":"step"` and `"seq":2` in the array. This marker lets you
separate setup from the events your test produces.

To read only later events, pass the number you received. With the key
idle, the next call waits one second and returns `[]`.

```sh
rsk-emu events alice --after 2 --timeout 1
```

### Stop the key

```sh
rsk-emu stop alice
rsk-emu list
```

Look for `"state":"stopped"` in the first reply. The list should no
longer include `alice`. Other running keys stay on the list.

If a command cannot find `alice`, check `rsk-emu list` in the terminal
where you started it. Use the same user account and `RSK_EMU_HOME`
in both terminals.

## Check the emulator in CI

Use the same commands to check a runner before starting your tests.
This checks the USB/IP export and event log. A browser test also needs
[a local USB connection](../connections.md).

Save <a href="#check-emu" data-example="check-emu">check_emu.py</a>.
Run it with Python 3 and `rsk-emu` on your path. It uses only the
standard library and picks a new key name for each run.

```sh
python3 check_emu.py
```

<details id="check-emu">
<summary>check_emu.py</summary>

```python
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
import json
import subprocess
import uuid


def cli(*args):
    output = subprocess.check_output(["rsk-emu", *args], timeout=30)
    return json.loads(output)


name = "ci-" + uuid.uuid4().hex[:12]
subprocess.run(
    ["rsk-emu", "start", "--name", name, "--export-only"],
    check=True, stdout=subprocess.DEVNULL, timeout=30,
)
try:
    status = cli("status", name)
    if not status["listening"] or status["host"]:
        raise SystemExit("Expected a USB/IP export without a local host")

    marker = cli("step", name)["step"]
    events = cli("events", name, "--after", "0")
    if not any(e["event"] == "step" and e["seq"] == marker for e in events):
        raise SystemExit(f"Missing step {marker} in the event log")
    print(f"Found step {marker} on {name}")
finally:
    cli("stop", name)
```

</details>

Look for `Found step` and the number returned by `step`. If the marker
is missing, the script exits with an error. The `finally` block stops
the key after either result.

To check both Native and Picoem in the same job, [choose a runner
without USB](../ci.md) and try `bash run_keys.sh export`. That example
uses pytest and verifies a recording for each backend.

## Try a browser

[Set up local USB](../overview.md#start-here), then start a fresh key
without `--export-only`. Wait for `ready` to become `true`.

```sh
rsk-emu start --name alice
rsk-emu status alice
```

[Start the sample site](../first-key.md#start-the-sample-site) and choose
**Register**. Keep this key running and [answer the prompt in the
terminal](../control.md#answer-a-browser-request). You can also run
`rsk-emu attach alice` to use **Press BOOT** in the desktop.
When you finish, run `rsk-emu stop alice`.

For automation, [wrap your test command](../ci.md#a-reusable-shell-step)
or [check how the CLI reports errors](../reference/cli.md#use-the-cli-in-a-script).
