<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Try a display key in a browser

Load a [display board](../guides/display.md) firmware file in a browser
tab. You can tap the screen, try a firmware update and sign in to the
test account on the page. Other tabs and applications cannot use this key.

To try a passkey without building anything, open the
[WebAuthn Playground](https://demo.rskey.dev/). To connect your own
site to a USB key, use the [desktop emulator](desktop.md) or
[control a key from the terminal](cli.md). For an automated browser
test, [run Playwright with a USB key](sdk/playwright.md).

**Use test accounts only.** The browser stores the virtual flash and
fuses without protection. Reloading the page keeps the key.

## Build the page

Start in the root of the [rsk-emu checkout](install/source.md#prepare-the-checkout).
You need Rust, `wasm-bindgen-cli` at the version pinned in `web/Cargo.toml`
(0.2.129), Binaryen for `wasm-opt` and Python 3 to serve the files locally.
The included board runs without a USB/IP driver.

```sh
rustup target add wasm32-unknown-unknown
cargo install wasm-bindgen-cli --version 0.2.129 --locked
cargo emu web
python3 -m http.server --directory target/web --bind 127.0.0.1 8000
```

Open [localhost:8000](http://localhost:8000/) and look for **No firmware**.
Leave the terminal running. On a remote host, serve the contents of
`target/web` over HTTPS so the page can use WebAuthn and storage locks.

## Load firmware

Choose a `-display.uf2` file from the
[firmware releases](https://github.com/RS-Key/RS-Key/releases) or
[build one](../guides/display.md#building-and-flashing).
Both display board revisions work. Drop the file on the page and wait
for the screen to light up. The file stays in this browser.

| Control | What it does |
|---|---|
| Screen | Touch, hold and slide |
| Button on the side of the board, or Space | The board's power button |
| **Replug** | Unplugs the board and plugs it in again |
| **Change firmware** | Boots another file over the same flash, as an update does |
| **Erase key** | Removes the key, its fuses and the firmware from this browser |

Only one tab can run the key at a time. Close the other tab if the key
is already in use.

## Register and sign in

1. Wait for **Connected**. On a fresh key, select **Continue without PIN**
   for this test. The optional device PIN protects the menus. Leave
   **Require the key's FIDO PIN** off on the page.
2. Keep the name `alice` and choose **Register**. On **Add passkey**,
   check the domain (`localhost` for the local server) and account.
   Tap **Save**. The page shows **Registered alice. Now sign in.**
3. Choose **Sign in**. On **Sign in?**, press **Hold to approve** until
   the bar fills. Look for **Signed in as alice. The signature is valid.**

If the page says **Answer on the key's screen**, look at the virtual
board. If the screen stays black, [check the display build](../guides/display.md#building-and-flashing)
and use **Change firmware** to select the correct file.

To require verification, set a FIDO PIN on the key under
**Settings → Security → Set FIDO PIN** and enable **Require the key's FIDO PIN**
on the page. For physical boards, see [touchscreen setup](../guides/display.md).

## Embedding the emulator

The WebAssembly host also works with clients that provide their own WebAuthn
adapter. The small test site above requests only `credProps`. An adapter can
set credential blobs, PRF inputs and large blob operations on `Call` before
`Board.start`. Supply the WebAuthn PRF salt hashes, a fresh IV for each
exchange and a fresh nonce for each encrypted blob write. Compress large
blobs with raw DEFLATE and pass the original byte count separately. The
host handles both direct blob operations and the RS-Key encrypted array.

Poll `Board.packet()` while a call is running. Each entry describes one CTAP
request or reply, timed in emulated milliseconds from the start of the call.
PIN/UV commands and sensitive extension exchanges expose only the command,
status, length and time. Other packets can identify an account. Keep traces
private and discard them after inspection. Read PRF results from the outcome
only for the chosen credential. Never log or persist the results.

## What it does not do

- Other sites and other programs do not see this key. The page replaces the
  WebAuthn API for itself only. To connect a browser or an SSH client, use the
  [desktop emulator](overview.md).
- It speaks FIDO2 only. PIV, OpenPGP and OATH show on the screen, but no host on
  the page can reach them.
- The built-in test site answers only `credProps`. It returns `none` when
  a site does not ask for attestation.
- The panel, touch controller and USB are models. The page shows the
  speed when the computer falls behind. See the [emulator's limits](limits.md).

## Check the Playground bindings

Run the check from `rsk-emu` with your display file at `target/display.uf2`.
Use a separate checkout of [RS-Key/demo](https://github.com/RS-Key/demo).
Install its dependencies with Node 24 and `npm ci`. Pass the checkout as
the third argument to run the extension checks with the Playground parser.

```sh
node web/test/boot.mjs target/web target/display.uf2 ../demo
```

This checks CTAP packets, PRF, largeBlob and signatures after reloading the
virtual key. Keep the generated JavaScript and WebAssembly together when
testing a new build in the Playground. Its handwritten declarations and
the browser UI live in the demo repository.
