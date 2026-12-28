<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Register and sign in locally

Register a passkey for Alice on a local site. Approve a sign-in,
deny the next one and try again. Watch what happens to her account
after each answer.

<div data-session="desktop"></div>

Use a temporary Native button key with manual confirmation. If you
connected one during installation, keep it running. Disconnect physical
keys and use a single test tab. Without a USB client you can
[check the export](#without-a-usb-driver) or [try a display UF2](web.md).

## Start the sample site

The sample site runs on your computer. It gives you one test account,
Alice, and verifies each sign-in. You need Python 3 and a browser with
WebAuthn JSON support. If you have not started a virtual key yet,
[connect one](#open-a-key) before choosing **Register**.

Save <a href="#site-py" data-example="site-py">site.py</a> and
<a href="#site-html" data-example="site-html">site.html</a> together in
a new directory. You can also expand the filenames below and copy the
code. Start the server from that directory.

<details id="site-py">
<summary><code>site.py</code> — serve the test account and verify WebAuthn responses</summary>

```python
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors

"""One disposable account on localhost. Requires python-fido2 2.x."""

from http.server import BaseHTTPRequestHandler, ThreadingHTTPServer
import json
import os
from pathlib import Path
import sys
from threading import Lock

from fido2.server import Fido2Server
from fido2.webauthn import (
    AuthenticationResponse, PublicKeyCredentialRpEntity, PublicKeyCredentialUserEntity,
)


class Account:
    def __init__(self, origin, policy):
        rp = PublicKeyCredentialRpEntity(id="localhost", name="Local key test")
        self.server = Fido2Server(rp, verify_origin=lambda value: value == origin)
        self.policy = policy
        self.reset()

    def reset(self):
        self.key = self.pending = None
        self.signed_in = False

    def handle(self, path, data):
        if path == "/status":
            return {"registered": self.key is not None, "signedIn": self.signed_in}
        self.signed_in = False
        previous, self.pending = self.pending, None
        if path == "/reset":
            self.reset()
        elif path == "/register" and self.key is None:
            user = PublicKeyCredentialUserEntity(id=os.urandom(16), name="alice", display_name="Alice")
            options, state = self.server.register_begin(
                user, authenticator_attachment="cross-platform", user_verification=self.policy)
            self.pending = "/created", state
            return dict(options.public_key)
        elif path == "/login" and self.key:
            options, state = self.server.authenticate_begin([self.key], user_verification=self.policy)
            self.pending = "/asserted", state
            return dict(options.public_key)
        elif previous and previous[0] == path:
            if path == "/created":
                auth = self.server.register_complete(previous[1], data)
                if auth.credential_data is None:
                    raise ValueError("Missing credential")
                self.key = auth.credential_data
            else:
                reply = AuthenticationResponse.from_dict(data)
                self.server.authenticate_complete(previous[1], [self.key], reply)
                auth = reply.response.authenticator_data
                self.signed_in = True
            return {"UP": auth.is_user_present(), "UV": auth.is_user_verified()}
        elif path != "/logout":
            raise ValueError("Unexpected step")
        return {}


class Handler(BaseHTTPRequestHandler):
    def reply(self, body, mime, code=200):
        self.send_response(code)
        self.send_header("Content-Type", mime)
        self.send_header("Content-Length", str(len(body)))
        self.send_header("Cache-Control", "no-store")
        self.send_header("X-Frame-Options", "DENY")
        self.end_headers()
        self.wfile.write(body)

    def do_GET(self):
        if self.path != "/" or self.headers.get("Host") != self.server.host:
            return self.send_error(404)
        self.reply(Path(__file__).with_name("site.html").read_bytes(), "text/html")

    def do_POST(self):
        if (self.headers.get("Origin") != "http://" + self.server.host
                or self.headers.get("Host") != self.server.host
                or self.headers.get_content_type() != "application/json"):
            return self.send_error(403)
        try:
            size = int(self.headers.get("Content-Length", "0"))
            if not 0 < size < 65536:
                raise ValueError("Invalid request length")
            data = json.loads(self.rfile.read(size))
            with self.server.lock:
                result = self.server.account.handle(self.path, data)
        except (ValueError, KeyError, TypeError, IndexError):
            self.reply(b'{"error":"Rejected"}', "application/json", 400)
        else:
            self.reply(json.dumps(result).encode(), "application/json")


if __name__ == "__main__":
    with ThreadingHTTPServer(("127.0.0.1", 8765), Handler) as http:
        http.lock = Lock()
        http.host = "localhost:8765"
        policy = "required" if "--uv" in sys.argv else "discouraged"
        http.account = Account("http://" + http.host, policy)
        print("http://" + http.host, "UV", policy, flush=True)
        try:
            http.serve_forever()
        except KeyboardInterrupt:
            pass
```

</details>

<details id="site-html">
<summary><code>site.html</code> — register, sign in and cancel from the browser</summary>

```html
<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->
<!doctype html>
<meta charset="utf-8">
<title>Local security key test</title>
<style>
  :root { color-scheme: light; --paper: #f8fbff; --ink: #101a2b; --edge: #cdd7e3;
    --control: #fff; --action: #0069e5; --on-action: #fff; --hover: #004fb9 }
  @media (prefers-color-scheme: dark) {
    :root { color-scheme: dark; --paper: #202121; --ink: #e7e8e5; --edge: #444745;
      --control: #282929; --action: #8db9dc; --on-action: #171818; --hover: #b4dbfa }
  }
  body { max-width: 35em; margin: 10vh auto; font: 16px/1.5 Geist, Arial, sans-serif;
    padding: 16px; background: var(--paper); color: var(--ink) }
  h1 { font-size: 28px; line-height: 1.2; font-weight: 550; letter-spacing: -.03em }
  button { font: inherit; margin: 0 4px 8px 0; padding: 8px 12px; min-height: 44px;
    color: inherit; background: var(--control); border: 1px solid var(--edge); border-radius: 8px }
  :is(#register, #login):enabled { background: var(--action); color: var(--on-action); border-color: transparent }
  button:enabled:hover { cursor: pointer; border-color: var(--hover) }
  button:focus-visible { outline: 2px solid var(--action); outline-offset: 2px }
  button:disabled { opacity: .55 }
  #state { border-block: 1px solid var(--edge); padding: 12px 0; font-weight: 550 }
</style>
<h1>Local security key test</h1>
<p>Choose your USB security key. Reset removes Alice’s registration from this server.</p>
<p id="state" aria-live="polite"></p>
<button id="register">Register</button><button id="login">Sign in</button>
<button id="logout">Sign out</button><button id="reset">Reset</button>
<button id="cancel" hidden>Cancel</button>
<p role="status" id="result"></p>
<script type="module">
const state = document.querySelector('#state')
const result = document.querySelector('#result')
const buttons = document.querySelectorAll('button:not(#cancel)')
const cancel = document.querySelector('#cancel')
async function post(path, body = {}) {
  const reply = await fetch('/' + path, {method: 'POST', headers: {'Content-Type':'application/json'},
    body: JSON.stringify(body)})
  if (!reply.ok) throw new Error('Rejected by server')
  return reply.json()
}
async function refresh() {
  const s = await post('status')
  state.textContent = 'Alice · ' + (s.registered ? 'registered' : 'no key') +
    (s.signedIn ? ' · signed in' : ' · signed out')
  buttons.forEach(b => b.disabled = ({register:s.registered, login:!s.registered || s.signedIn,
    logout:!s.signedIn, reset:false})[b.id])
}
async function act(op) {
  buttons.forEach(b => b.disabled = true)
  result.textContent = ''
  try {
    const data = await post(op)
    if (op === 'register' || op === 'login') {
      result.textContent = 'Waiting for the USB key…'
      const create = op === 'register'
      const publicKey = create ? PublicKeyCredential.parseCreationOptionsFromJSON(data)
                              : PublicKeyCredential.parseRequestOptionsFromJSON(data)
      const controller = new AbortController()
      cancel.hidden = false
      cancel.onclick = () => controller.abort()
      const reply = await navigator.credentials[create ? 'create' : 'get']({
        publicKey, signal: controller.signal
      })
      cancel.hidden = true
      const flags = await post(create ? 'created' : 'asserted', reply)
      result.textContent = (create ? 'Registered' : 'Signature verified') +
        ' · UP ' + flags.UP + ' · UV ' + flags.UV
    }
  } catch (error) {
    await post('logout')
    result.textContent = 'Operation failed or cancelled (' + error.name + ')'
  } finally {
    cancel.hidden = true
    await refresh()
  }
}
buttons.forEach(b => b.onclick = () => act(b.id))
await refresh()
</script>
```

</details>

**Linux and macOS**

```sh
python3 -m venv .venv
source .venv/bin/activate
python -m pip install "fido2>=2,<3"
python site.py
```

**Windows PowerShell**

```powershell
py -3 -m venv .venv
.\.venv\Scripts\Activate.ps1
python -m pip install "fido2>=2,<3"
python site.py
```

If PowerShell blocks activation, use `.\.venv\Scripts\python.exe` in
place of `python` on the last two lines. If your shell already provides
`fido2` 2.x, run `python site.py` directly.
Whichever method you use, leave that terminal open. Expect this line.

```text
http://localhost:8765 UV discouraged
```

Open [http://localhost:8765](http://localhost:8765) in a browser with
WebAuthn JSON support. The page should say **Alice · no key · signed out**.
Use the exact hostname and port. The server checks the origin, so opening
`site.html` directly or substituting `127.0.0.1` will fail.

## Open a key

Choose the [desktop](desktop.md) or the [CLI](cli.md). A browser needs the
[USB client for your OS](overview.md#start-here). If you already see
**Connected**, [continue to registration](#recognize-the-browser-prompt).

### In the desktop app

1. Open `rsk-emu` and open **Settings → USB/IP → Open**.
   Check for **USB client detected**, then close diagnostics.
2. Select **New virtual key** in Focus, or **New key** on the toolbar. Give the key an unused name such as `alice`.
   Select **RP2350-One** and **Native**. Leave **Keep in library** off
   in **State & build**. In **Input & USB**, leave **Confirm presence
   automatically** and **Export only** off.
3. Click **Start key**. In **Focus**, wait for **Connected** and
   **Ready for requests**.

<details>
<summary>Native button key settings</summary>

[![New key with the RP2350-One and Native selected before configuring the host USB client](../images/emulator/native-new.png)](../images/emulator/native-new.png)

</details>

If the footer says **USB client unavailable**, finish [USB setup](overview.md#start-here)
before trying to register. The site's account is always Alice. The name in the emulator identifies
the device. If yours is `default`, use `default` in place of `alice` in
every command below. You can use the desktop throughout.

### In a second terminal

Run `rsk-emu doctor` and check for `"host":true`. If it is false,
read `diagnosis` and finish [USB setup](overview.md#start-here).

```sh
rsk-emu start --name alice
rsk-emu status alice
```

Look for `"ready":true` and a value for `hid`. If the key is missing,
[check local attachment](troubleshooting.md). On Linux you may need
[`--sudo-usbip`](install/linux.md#set-up-usbip) on the start command.
To follow the same key in the window, run `rsk-emu attach alice` in
another terminal.

## Recognize the browser prompt

Click **Register**. If the browser offers a choice, pick **Security key**
or **USB security key**. Choosing a phone or a system passkey sends the
request elsewhere.

<details>
<summary>Chrome’s security key prompt for localhost</summary>

[![Chrome for Testing on Linux asking for a security key for localhost](../images/emulator/chooser.png)](../images/emulator/chooser.png)

</details>

The browser can show this dialog before it finds a device. Switch to
the emulator and look for **Press BOOT**. Under **Workbench → Events**,
open `MakeCredential` and check that the relying party is `localhost`.
`GetInfo` alone means the browser has queried the key's capabilities.

Check that `alice` is selected before answering. With [several keys
connected](desktop/workspace.md#work-with-two-keys), the controls apply
only to the selected key.

## Exercise both outcomes

### Finish registration

Click **Press BOOT** in the emulator **or** use the following commands
to inspect and answer the pending prompt from the terminal.

```sh
rsk-emu prompt alice
rsk-emu touch alice
```

When the site says **registered · signed out**, the server has stored
the public key. **Sign in** is now available. Keep the virtual key running.

<details>
<summary>Registered and signed out</summary>

[![Alice has registered a key and can now choose Sign in](../images/emulator/registered.png)](../images/emulator/registered.png)

</details>

### Sign in

Click **Sign in** and confirm the new request. The browser asks for
`GetAssertion`. The key signs a response to a fresh challenge and the
server verifies it against the public key from registration.

<details>
<summary>The server’s signature verdict</summary>

[![The server reports Signature verified and Alice is signed in](../images/emulator/success.png)](../images/emulator/success.png)

</details>

Look for **Signature verified** and **signed in**. **UP true** means the
key reported user presence. The default exercise allows **UV false**.
To require a PIN or on-device verification, follow
[PINs and verification](verification.md).

### Refuse a sign-in and retry

1. Choose **Sign out**, then **Sign in**. Wait for a fresh prompt.
2. Click **Deny** on the Native key or run `rsk-emu deny alice`.
3. In [Events](desktop/events.md) or `rsk-emu inspect alice`, find the
   `denied` event and the `GetAssertion` reply with **Operation denied**
   (`0x27`).
4. If the browser keeps looking for another key, dismiss its chooser
   and click **Cancel** on the site. Alice should still be **registered**
   and **signed out**.

<details>
<summary>Alice’s account after denial</summary>

[![After denial and cancellation the registration remains and the site shows signed out](../images/emulator/denied.png)](../images/emulator/denied.png)

</details>

**Operation failed or cancelled** also appears if you cancel in the
browser before the key answers. The event and reply in step 3 tell you
the key refused the request. Click **Sign in** again and confirm.
You should get **Signature verified** without registering again.

## If you get stuck

| What you see | Next step |
| --- | --- |
| The server cannot bind port 8765 | Check for a copy already running. All tabs share one registration and one pending operation. |
| No prompt and no `MakeCredential` | Check the selected authenticator and [try GetInfo](integrations.md#read-fido-capabilities) under the same account. |
| Registration succeeds without a touch | Check automatic confirmation and [the firmware build](backends.md#check-a-button-build-before-testing-refusal). |
| The site remembers Alice but the key was stopped | A new temporary key has different credentials. Click **Reset** on the site and register the new key. |

## Run the same check in CI

The [Playwright test](sdk/playwright.md) registers Alice, denies one
sign-in and verifies the retry. Check the server’s account state after
each step. For a CI worker with a USB client and Chromium, [download
the display test](ci.md#collect-a-browser-run-in-ci). Stop your manual
site first so the fixture can bind port 8765.

## Finish or keep the registration

Closing the window leaves the key running. Reopen `rsk-emu` or run
`rsk-emu attach alice` to return to it. To continue with the
[SDK](sdk/python.md), sign out and leave the site and key running.

- **Temporary key.** Click **Reset** on the site to forget the
  registration. In **Workbench**, choose **… → Stop** or run
  `rsk-emu stop alice`. This discards the key and its credentials.
- **Saved key.** If you enabled [Keep in library](library.md) when
  creating the key, sign out and leave the site running. Stop the
  key, then open **Workbench → Library**. Start the same `alice` and
  choose **Sign in** on the site. You can reuse the registration.

Press Ctrl+C in the site terminal when finished. This clears the
server's in-memory account even if you saved the key.

## Without a USB driver

You can check that the emulator is running before installing the USB
client. Use a separate temporary key.

```sh
rsk-emu start --export-only --name trial
rsk-emu status trial
rsk-emu stop trial
```

Before import, `listening` is true and `usb` is false. A local browser
has no HID interface for this export. To use it elsewhere,
[attach an external host](external-usb.md). To use your own project on
this machine, install the host client and [run an existing test](existing-tests.md).
