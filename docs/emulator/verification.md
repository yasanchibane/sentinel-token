<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Test verification and retry budgets

For a website, require user verification (UV) and check the signed
assertion at the server. For PIN changes and retry counts, talk directly
to a disposable key. A browser can reuse a verification token and skip
a prompt.

| Question | Where to check |
| --- | --- |
| Did the key accept the PIN? | The relevant `ClientPIN` reply in **Events** |
| Did the key verify the user for this sign-in? | **User verified** on the final `GetAssertion` reply |
| Did the website accept the sign-in? | The relying party's signature check, UV policy and signed-in state |
| How many guesses remain? | [Read the retry counter](#check-a-wrong-pin-and-change-it) directly |

To automate the website check, [run the display test](ci.md#collect-a-browser-run-in-ci).
The test checks the signed-in account after a refusal and a retry.
Use the [separate PIN test](#check-a-wrong-pin-and-change-it) to
exercise the retry counter on a disposable key.

## Client PIN

Use [pin.toml](profiles.md#give-alice-a-test-pin) from [Create a device profile](profiles.md).
It sets Client PIN `04829071`, minimum length 6 and `always_uv = true`.
The site's UV requirement and the key's policy are independent. In
this exercise both require verification.

1. Follow the [local site setup](first-key.md#start-the-sample-site)
   with Python and `fido2` 2.x. Start the server with `python site.py --uv`.
   If a previous server is running, stop it first. Expect
   `http://localhost:8765 UV required`.
2. In a second terminal, start a temporary button key from the
   directory containing `pin.toml`. Open the window on the same key.

```sh
rsk-emu start --name trial --profile pin.toml
rsk-emu attach trial
```

Open [localhost](http://localhost:8765), choose **Register** and
select the security key. Enter the test PIN when the client asks.
Read each prompt and confirm the operation you started. Once the site
says Alice is registered, choose **Sign in**.

### Why did it ask for a second touch?

Open **Workbench → Events** and search for `ClientPIN`. The client
can ask for permission to use a PIN token and later ask the key to
sign. Either operation can require confirmation. Clear the search
before looking for the final `GetAssertion`.

[![A refused PIN request leaves the site signed out. On retry the key issues a PIN token and signs an assertion with UP and UV set](../images/emulator/pin-uv.svg)](../images/emulator/pin-uv.svg)

In the diagram, declining the first request on a Native button key
produced `27` for `ClientPIN` at **#66**. The account stayed signed out.
On retry, the client received a token at **#75** and ran a preliminary
check. The key requested presence again to sign at **#80**. The user
confirmed and the key returned the assertion at **#84**.

The screenshot below shows a separate run. Select the last successful
**FIDO · GetAssertion** reply. In **Details**, check that **Request #51**
names `localhost` and **Response #55** shows `00`, **User present** and
**User verified** both true. Event numbers depend on the session.

<details>
<summary>Verified assertion at event 55</summary>

[![Event inspector pairs request 51 with response 55 for localhost. The key reports success, user presence and verification.](../images/emulator/uv-accepted.png)](../images/emulator/uv-accepted.png)

</details>

Check the signature at the server even when both flags are set.
With the same Python FIDO client, sign-in took two confirmations on
the Native button key and one on Picoem. The number can change with
the client, backend and token state.

In the browser, look for **Signature verified · UP true · UV true**
and **signed in**. For a refusal test, sign out, try again and
[decline the prompt](desktop/input.md#button). Cancel any remaining
browser chooser and check that Alice stayed signed out.

Stop this key with `rsk-emu stop trial`. Restart the sample server
before registering a different device. It keeps one account in memory.

## Check a wrong PIN and change it

Save <a href="#check-pin-py" data-example="check-pin-py">check_pin.py</a> below and [pin.toml](profiles.md#give-alice-a-test-pin)
in the same directory. Use the Python environment from the site
exercise. You need a working local USB connection. Close the site
and disconnect other test clients before running the script.

<details id="check-pin-py">
<summary><code>check_pin.py</code> — check a rejected PIN, change it and verify the new PIN</summary>

```python
"""Exercise the documented test PIN on a new temporary RS-Key."""

import argparse
import json
import os
from pathlib import Path
import secrets
import subprocess

from fido2.ctap import CtapError
from fido2.ctap2 import ClientPin, Ctap2
from fido2.hid import open_device


def run(*args):
    return subprocess.check_output(["rsk-emu", *args])


def check(device):
    ctap = Ctap2(device)
    info = ctap.info
    if not (info.options.get("clientPin") and info.options.get("alwaysUv")
            and info.min_pin_length == 6):
        raise RuntimeError("Expected the PIN policy from pin.toml")

    pin = ClientPin(ctap)

    def verify(value):
        pin.get_pin_token(value, ClientPin.PERMISSION.GET_ASSERTION, "localhost")

    before = pin.get_pin_retries()[0]
    if before < 3:
        raise RuntimeError("Too few attempts left")
    try:
        verify("04829072")
    except CtapError as error:
        if error.code != CtapError.ERR.PIN_INVALID:
            raise
    else:
        raise RuntimeError("Unexpected success with the wrong PIN")

    after = pin.get_pin_retries()[0]
    print(f"PIN_INVALID, retries {before} -> {after}")
    if after != before - 1:
        raise RuntimeError("Expected one fewer retry")

    verify("04829071")
    pin.change_pin("04829071", "57820164")
    verify("57820164")
    print("Original PIN accepted, PIN changed, new PIN accepted")


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("backend", choices=["native", "picoem"], nargs="?", default="native")
    args = parser.parse_args()
    name = "pin-" + secrets.token_hex(4)
    profile = Path(__file__).with_name("pin.toml")
    run("start", "--name", name, "--backend", args.backend, "--profile", profile, "--auto")
    try:
        status = json.loads(run("status", name))
        path = status["hid"]
        if not status["ready"] or not path:
            raise RuntimeError("No local FIDO interface for the temporary key")
        with open_device(path.encode() if os.name == "nt" else path) as device:
            check(device)
    finally:
        run("stop", name)


if __name__ == "__main__":
    main()
```

</details>

```sh
python check_pin.py native
python check_pin.py picoem
```

Each command creates a new temporary button key, uses the HID path
reported for that key and stops it on exit. The script enables
automatic presence for the PIN operations. Run it on an isolated
test host with the unmodified example profile. No SDK or browser is
required.

Both backends printed the following on fresh keys.

```text
PIN_INVALID, retries 8 -> 7
Original PIN accepted, PIN changed, new PIN accepted
```

The script checks the PIN policy in GetInfo, tries `04829072` once
and reads the counter **before** trying the right PIN. It then verifies
`04829071`, changes it to `57820164` and obtains a fresh token with the
replacement. The file stays unchanged for the next run.

<details>
<summary>ClientPIN failure in a separate session</summary>

[![A separate Native session shows a one-byte ClientPIN error 31 Incorrect PIN and masks the private request](../images/emulator/invalid-pin.png)](../images/emulator/invalid-pin.png)

</details>

In **Workbench → Events**, select the failed **FIDO · ClientPIN**
reply. Here **#17** returned `31` for request **#13**. Compare the
[successful exchange after the change](../images/emulator/valid-pin.png).
Reply **#37** returned `00` for request **#33**. The inspector
hides the protected bytes in both exchanges.

### Recover from a block

| CTAP reply | What happened | What to do |
| --- | --- | --- |
| `27` Operation denied | The user refused the operation | Start a new attempt in the client |
| `31` PIN invalid | The key rejected the PIN | Read the remaining budget before another attempt |
| `34` PIN authentication blocked | The key requires a power cycle | Stop sending PINs. Use **Restart**, reopen the HID path and check the budget |
| `32` PIN blocked | The persistent retry budget is exhausted | Discard the temporary test key and start fresh, or [fork a clean snapshot](snapshots.md) |

A USB disconnect alone does not replenish retries. If a timeout
occurs, check the last prompt, the USB status and the site before
sending anything else. A client timeout can happen before the device
deadline. For a deliberate timeout, leave one prompt unanswered and
check that the site remains signed out.

## Verify on the display

Save the following as <a href="#screen-toml" data-example="screen-toml">screen.toml</a>. The device PIN unlocks the screen.
The FIDO PIN verifies the user during a FIDO operation.

<div id="screen-toml">

```toml
version = 1

[build]
board = "waveshare-rp2350-touch-lcd-2.8"

[device]
pin = "681902"

[fido]
pin = "481930"
```

</div>

In **Device profile → Board & USB**, select **Touch LCD 2.8″**. Set
[**Screen PIN** and **FIDO Client PIN**](../images/emulator/screen-pins.png)
under **PINs & secrets**. Inline values turn off autosave. For the
terminal exercise, use the example file above or export a disposable
copy with **Export .toml**. The file selects the board.

```sh
rsk-emu start --name panel --profile screen.toml
rsk-emu attach panel
```

### Unlock the menus

<details>
<summary>Ready screen with locked menus</summary>

[![Focus shows Ready on the firmware display. USB is connected and Unlock menus is available.](../images/emulator/unlock-display.png)](../images/emulator/unlock-display.png)

</details>

Once USB is ready you can use FIDO with the menus locked. To browse
the key, tap **Unlock menus** and enter **681902**. Check `status` for
`ready=true` and a HID path before starting a client. Native and Picoem
can take different amounts of time to expose the interface.

### Recognize a FIDO prompt

Start the local site with `--uv` and register again. If the client requests
a token, read the permissions first. Hold to approve registration or a
combined request. For sign-in alone, check for `localhost` and tap
**Allow**. You still need to approve the actual sign-in separately.

<details>
<summary>Sign-in permission for localhost</summary>

[![The key asks whether to let localhost request sign-in. Deny and Allow appear on the touchscreen.](../images/emulator/uv-access.png)](../images/emulator/uv-access.png)

</details>

<details>
<summary>FIDO PIN keypad</summary>

[![The firmware keypad is labelled FIDO PIN. The previous host access prompt has closed](../images/emulator/uv-keypad.png)](../images/emulator/uv-keypad.png)

</details>

**FIDO PIN.** Enter **481930** on the key and tap the check mark.
For registration, verify the domain on the
[save screen](../images/emulator/uv-register.png) and tap **Save**.
For sign-in, check the domain and account again. Keep **Hold to
approve** pressed until the key responds. A short tap leaves the
request pending.

<details>
<summary>Approval controls for localhost</summary>

[![Sign in to localhost with Deny and Hold to approve on the firmware screen](../images/emulator/uv-sign-in.png)](../images/emulator/uv-sign-in.png)

</details>

**Test a refusal.** Sign out and try again. Tap the back arrow on
the FIDO PIN keypad to cancel.
Check that the account stays signed out. Start a new sign-in, answer
the new prompts and check the verified signature and both flags.
This sequence worked with the Python FIDO client on Native and
Picoem. A browser may instead ask for the Client PIN in its own
dialog.

Stop the key with `rsk-emu stop panel`. To repeat with Picoem, add
`--backend picoem` to the start command. For browser automation see
[Playwright](sdk/playwright.md#require-user-verification).
PIV, OpenPGP and OATH use [their own credentials](reference/profile.md#application-settings).
