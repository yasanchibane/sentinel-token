<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Control a running key

Run `rsk-emu` in one terminal while an application uses the same key
through USB. Read the pending prompt, decide whether to answer and
check what the application did with the reply.

<div data-cases="Who can write to demo?">

| State | Command | Selected output | Meaning |
| --- | --- | --- | --- |
| Claimed | `rsk-emu status demo` | `{"controller":"client","control_epoch":1}` | A CLI client has claimed input. Reading status still works. |
| Busy | `rsk-emu step demo` | `busy · input belongs to another controller` | A marker changes state. The command exits 1. Ask the holder to [release the lease](#reserve-input-for-a-short-operation). |
| Released | `rsk-emu status demo` | `{"controller":null,"control_epoch":2}` | After the holder yields, a new controller can claim the key. Read the current prompt before answering. |

</div>

For a first run, [try the terminal without a driver](cli/first-key.md).
To [answer a browser request](#answer-a-browser-request), connect
a local USB key. Use the same user and `RSK_EMU_HOME` in both terminals.

[![The application uses USB. An observer reads events while a controller sends input to the same owner.](../images/emulator/control-clients.svg)](../images/emulator/control-clients.svg)

## Try the CLI without a USB driver

Start a separate key for this exercise. The [first terminal
guide](cli/first-key.md) explains how to check the export and mark the
event log. Here you will use two terminals to share control.

```sh
rsk-emu start --name demo --export-only
rsk-emu status demo
```

Look for `state` set to `exported`, `listening` true and `host` false.
Leave `demo` running. A local `connect` will fail because this key
expects an [external USB consumer](external-usb.md).

<details>
<summary>Driverless CLI output</summary>

[![A terminal shows a null prompt, step 2, an empty page and the expected rejection of connect on an export-only key.](../images/emulator/cli-demo.png)](../images/emulator/cli-demo.png)

</details>

## Inspect without taking over

In another terminal, try these reads while someone
else controls the key.

```sh
rsk-emu capabilities demo
rsk-emu inspect demo
rsk-emu prompt demo
```

`capabilities` returns the same record as `status`. Look at `actions` for
what this configuration supports. `inspect` adds recent history and the
prompt. A new request can arrive between those reads. For a live feed,
start [the event watcher](api.md#follow-one-key) before the operation.

<a id="select-the-right-instance"></a>

**Several keys running?** Use the name from `list` on every command.
For a [saved key](library.md), you can also use its device ID. If someone
stops a key and reuses the name, its `session` changes. Pass the original
`--session` on writes to catch that change.

### Reserve input for a short operation

`step` writes to the timeline, so it needs the current lease if someone
has claimed input. Run one of these blocks as a unit. The lease lasts
15 seconds. Keep the token private.

**Linux and macOS**

```sh
lease=$(rsk-emu claim demo | python3 -c 'import json,sys; print(json.load(sys.stdin)["lease"])')
rsk-emu step demo --lease "$lease"
rsk-emu yield demo --lease "$lease"
```

**Windows PowerShell**

```powershell
$lease = (rsk-emu claim demo | ConvertFrom-Json).lease
rsk-emu step demo --lease $lease
rsk-emu yield demo --lease $lease
```

Between `claim` and `yield`, `rsk-emu step demo` without the token fails
with `busy`. Other clients can still read events. For longer tests, the
[SDK renews the lease](desktop/handoff.md). Use `take-control` only if
you intend to interrupt the current controller.

```sh
rsk-emu stop demo
```

To repeat with the firmware image, start with
`rsk-emu start --name demo --backend picoem --export-only` and follow the
same steps. Stop that key too.

## Answer a browser request

Use the [sample site](first-key.md#start-the-sample-site) and a working
[local USB connection](connections.md). If you already have `alice` open
in the desktop, skip `start`. Otherwise use a fresh button key.

```sh
rsk-emu start --name alice
rsk-emu status alice
rsk-emu step alice
```

Wait for the local key to be connected. Click **Register** on the site,
choose the USB security key and leave the browser waiting. In a terminal
read the pending request.

```sh
rsk-emu prompt alice
```

Check the request in [Events](desktop/events.md). On a manual button
key, look for `kind` of `presence` and `touch` in the prompt's `actions`.
If `prompt` prints `null`, wait for the browser to ask for a touch
and read it again. A `GetInfo` exchange alone needs no answer.

For a manual check, run `rsk-emu touch alice` once. The CLI looks up the
current prompt. Confirm registration on the site. On a subsequent
**Sign in**, try `rsk-emu deny alice` if that prompt offers `deny`.
The site should refuse the login. Start a new sign-in and touch again.
In the same flow Native offered both answers and Picoem offered only
`touch`.

### Bind the answer to the prompt you inspected

When two clients share a key, a later prompt could replace the one you
saw. On a **new** sign-in, save the prompt first. This PowerShell example
lets you inspect the saved object before deciding to touch.

```powershell
$p = rsk-emu prompt alice | ConvertFrom-Json
$p
```

If the request is yours, send its exact token.

```powershell
if ($p.actions -contains 'touch') {
    rsk-emu touch alice --session $p.session --request $p.request
}
```

On Linux or macOS you can keep the same check in a short Python script.
Run it only when you want to approve the pending sign-in.

```python
import json
import subprocess

p = json.loads(subprocess.check_output(["rsk-emu", "prompt", "alice"]))
if not p or "touch" not in p["actions"]:
    raise SystemExit("No touch request")
subprocess.run(["rsk-emu", "touch", "alice", "--session", p["session"],
                "--request", p["request"]], check=True)
```

A `stale` error means the answer no longer applies. Inspect the new
prompt before deciding what to do. For a display, follow the
[screen prompts](desktop/input.md) or try [selection from the CLI](reference/cli.md#answer-a-screen-prompt).

## Unplug, reconnect or stop

On a locally attached key, close open card or HID handles first.

```sh
rsk-emu disconnect alice
rsk-emu connect alice
rsk-emu status alice
rsk-emu stop alice
```

<a id="what-survives-a-restart"></a>

Reopen the host interfaces using the new `attachment` and paths. A
disconnect keeps the owner alive. `restart` reboots the worker. `stop`
ends the session and discards this temporary key's credentials.
<a id="use-the-library"></a>To keep a registration, [create a saved
key](library.md) before registering.

See the [command reference](reference/cli.md),
<a id="use-the-local-api-without-a-library"></a>[Control API examples](api.md)
and <a id="recover-an-interrupted-session"></a>[recovery guide](recovery.md).

## Related tasks

- <a id="try-a-disposable-copy"></a><a id="keep-a-key-or-copy-it"></a>[Try a disposable copy](snapshots.md)
- <a id="choose-a-profile"></a>[Choose a profile](profiles.md)
- <a id="select-a-build"></a>[Select a build](builds.md)
- <a id="build-prerequisites"></a>[Build prerequisites](install/source.md)
- <a id="choose-the-device-code"></a>[Choose the device code](backends.md)
- <a id="attestation-profiles"></a>[Attestation profiles](firmware-tests.md)
- <a id="exercise-the-virtual-key-without-a-usb-driver"></a>[Exercise the virtual key without a USB driver](protocol-tests.md)
- <a id="run-the-same-check-in-pytest"></a>[Run the same check in pytest](sdk/pytest.md)
- <a id="choose-which-interfaces-the-os-sees"></a>[Choose which interfaces the OS sees](connections.md)
- <a id="answer-a-request-or-press-the-button"></a>[Answer a request or press the button](desktop/input.md)
- <a id="inspect-requests-and-responses"></a>[Inspect requests and responses](desktop/events.md)
- <a id="record-a-device-session"></a>[Record a device session](recordings.md)
- <a id="revisit-a-failure"></a>[Revisit a failure](reproduction.md)
- <a id="external-usb-consumer"></a>[External USB consumer](external-usb.md)
