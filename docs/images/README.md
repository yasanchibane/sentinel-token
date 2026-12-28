<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# docs/images

Illustrations for the documentation. Referenced from the `docs/*.md` pages with
**relative** paths (`![…](images/foo.svg)`) so they render both on GitHub and in
the mdBook site.

- Prefer **SVG** for diagrams (crisp, tiny, no theme baked in), **PNG** for
  screenshots, **GIF/APNG** for motion. Keep binaries small: the versioned site
  duplicates `docs/` per build.
- Diagrams are hand-authored unless the Source column says **generated**.
  Follow the [brand book](https://rskey.dev/brand/#identity) and its
  [color tokens](https://rskey.dev/brand/tokens.css) in both themes.
  Copy the `#arcs` path at its original stroke width. Use `--action` for the
  arcs, `--blue` for emphasis, `--line` for dividers and `--edge` for borders.
  Match the landing page wires with 48% blue mixed into `--edge-hover`.
  Preserve the device LED colors and terminal output in both themes.
- Keep each SVG self-contained with `prefers-color-scheme`. Set titles in
  Geist at 22 px and weight 550. Use Geist Mono for commands and addresses.
  The book build embeds the fonts in its copies. Check the fallbacks on
  GitHub too. Use a 20 px dot grid for flows and plain backgrounds for tables.
- Leave about 6 SVG units of clear space between each connector and the node
  border. Measure from the painted edge of the arrowhead, including its stroke.
  Check both ends of a two-way arrow at phone width. Keep branch points joined.
- Third-party screenshots (browser dialogs, `ykman`, GnuPG, ...) keep their
  origin noted here.

| File | What | Source |
|---|---|---|
| `rp2350-one.webp`, `boards/` | RP2350-One still captured from the WebGL viewer, Token2 Pico and Touch LCD renders, textures and press animation | [RS-Key landing](https://github.com/RS-Key/landing/tree/be1d376/public), AGPL-3.0-only. Copy `press.js` and the gzip-compressed `.mesh` exports. Name the meshes `.mesh.gz`. |
| `one-controls.svg` | BOOT, RESET and LED on the RP2350-One | Embedded `rp2350-one.webp` with control labels |
| `picoforge-overview-{light,dark}.webp` | Device Overview with sample data, from [the landing page](https://github.com/RS-Key/landing) | [PicoForge](https://github.com/librekeys/picoforge/tree/92f9eab7e396071f7865e92e7b0302c1eaa2d91d) © 2026 Suyog Tandel and PicoForge contributors, [AGPL-3.0](https://github.com/librekeys/picoforge/blob/92f9eab7e396071f7865e92e7b0302c1eaa2d91d/LICENSE) |
| `usb-request.svg` | USB controller, framing and applet dispatch | [Architecture](../architecture.md) |
| `firmware-build.svg` | Combined ELF, UF2 and Secure Boot signing | [Build](../build.md) |
| `seed-export.svg` | Host export, PIN checks and finalization | [Threat model](../threat-model.md) |
| `audit-window.svg` | Eviction from the journal and the chain head | [Audit](../guides/audit.md) |
| `fleet-identity.svg` | Challenge, signature and enrollment record | [Fleet](../guides/fleet.md) |
| `emulator/focus-{button,screen}-{light,dark}.webp` | Button and touchscreen prompts in Focus | [Landing page](https://github.com/RS-Key/landing/tree/c66d811/public/assets), `emulator-{button,screen}-{light,dark}.webp` |
| `what-it-is.svg` | Original firmware overview linked from the changelog | RS-Key |
| `flash-map.svg` | RP2350-One 4 MB flash address map | original — from `firmware/memory.x` / `flash_storage.rs` |
| `flash-map-sizes.svg` | 4 MB vs 16 MB layout (how `FLASH_SIZE` scales it) | original — from `firmware/build.rs` |
| `ctaphid-frame.svg` | CTAPHID 64-byte init + continuation frame layout | original — from `protocol.md` §1.2 / [`rsk/ctaphid.py`](https://github.com/RS-Key/rsk-cli/blob/main/rsk/ctaphid.py) |
| `apdu-cases.svg` | ISO-7816 short-APDU cases 1–4 (header, Lc, data, Le) | original — from `protocol.md` §1.1 / [`rsk/ccid.py`](https://github.com/RS-Key/rsk-cli/blob/main/rsk/ccid.py) |
| `phy-record.svg` | EF_PHY TLV record + a worked three-record example | original — from `crates/rsk-phy/src/lib.rs` |
| `cred-box.svg` | FIDO credential box + 42-byte resident id byte layout | original — from `crates/rsk-fido/src/credential.rs` |
| `boot-flow.svg` | Boot sequence: bootrom → provision (pre-attach) → serve | original — from `firmware/src/main.rs` |
| `crate-graph.svg` | Crate dependency layers | The book generates this diagram from the workspace manifests with `scripts/checks/crate_graph.py`. |
| `otp-fuse-map.svg` | OTP rows RS-Key provisions, by page + write path | original — from [`rsk/otp.py`](https://github.com/RS-Key/rsk-cli/blob/main/rsk/otp.py) / `secureboot.py` |
| `secure-boot-chain.svg` | Host sign → BOOTSEL flash → bootrom verify chain | original — from `production.md` / `picotool seal` |
| `rollback-timeline.svg` | 48-bit rollback thermometer + boot decision | original — from `anti-rollback.md` |
| `led-status.svg` | Status-LED cheat sheet (state → colour/effect), SMIL-animated | original — from `guides/led.md` |
| `tui-cockpit.svg` | rsk-tui cockpit terminal mockup (Overview section) | original — modeled on the running cockpit ([rsk-tui](https://github.com/RS-Key/rsk-tui)), serial redacted |
| `threat-tiers.svg` | Defense tiers vs out-of-scope (what RS-Key defends) | original — from `threat-model.md` |
| `soft-lock-states.svg` | Soft-lock state machine (Sealed / Locked / Unlocked) | original — from `guides/soft-lock.md` |
| `seed-backup-window.svg` | Seed-export one-time window (No seed / Open / Finalized) | original — from `guides/seed-backup.md` |
| `backup-key-redundancy.svg` | Primary + backup key enrolled at each account | original — from `guides/backup-key.md` |
| `display-home.png` | Trusted display — Home / "Ready" screen | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-pin.png` | Trusted display — Device PIN pad | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-passkeys.png` | Trusted display — Passkeys (empty) | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-apps.png` | Trusted display — Apps browser | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-settings.png` | Trusted display — Settings menu | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-theme.png` | Trusted display — Display settings and current theme | original — display firmware running on Picoem at 240×320 |
| `display-theme-picker.png` | Trusted display — Theme list with the selected palette checked | original — display firmware running on Picoem at 240×320 |
| `display-locked.png` | Trusted display — Locked screen | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-approve.png` | Trusted display — Sign-in Approve / Deny prompt | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-approve-lookalike.png` | Trusted display — Approve prompt, padded look-alike rpId clipped to its registrable domain | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-register.png` | Trusted display — "Save new passkey?" enrollment prompt | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-service.png` | Trusted display — Passkeys — per-service detail (accounts, rename) | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-openpgp.png` | Trusted display — Apps — OpenPGP overview | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-piv.png` | Trusted display — Apps — PIV overview | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-oath.png` | Trusted display — Apps — OATH credential list | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-firmware.png` | Trusted display — Settings — Firmware (build, serial, secure-boot state) | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-audit.png` | Trusted display — Settings — Audit log | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |
| `display-backup.png` | Trusted display — Settings — Backup / seed-export window | original — rendered by `rsk_ui::render` at the panel's 240×320 (`rsk-emu raw --screenshots`) |

## Display themes

The display guide uses paired 240 × 320 PNGs. Keep the dark files here
and the light files under `light/` with the same names. Capture the Display
and Theme pages with `panel-read` on Picoem. The other screens use
[the emulator fixtures](https://github.com/RS-Key/rsk-emu/blob/main/src/shots.rs).
Render `shoot` once under
`Theme::Dark.with` and once under `Theme::Light.with`, using
`Theme::current()` for both Settings fixtures instead of their fixed
themes. The unmodified `--screenshots` command produces mixed themes.

## Emulator illustrations

Open the [emulator manual](../emulator/overview.md) for the corresponding
exercises. The SVGs in `emulator/` show the owner, session state,
engines, USB consumers, build selection, snapshots, retries and CI jobs.
The [Linux](emulator/linux-usb.svg), [macOS](emulator/macos-usb.svg) and
[Windows](emulator/windows-usb.svg) installation diagrams follow the same
key through each OS's USB stack.
The [source build diagram](emulator/compile.svg) maps the inputs in
[build.rs](https://github.com/RS-Key/rsk-emu/blob/main/build.rs)
to the [Cargo build](../emulator/install/source.md).
The [two-terminal diagram](emulator/test-process.svg) follows
[an existing test](../emulator/existing-tests.md) through the host USB
stack and shows where the user answers a request.
The [owner map](emulator/owner.svg) shows the process boundaries.
Follow [one assertion](emulator/assertion-flow.svg) through the Native
bridge and [compare the two workers](emulator/engines.svg). The
[session diagram](emulator/session.svg) separates state from build inputs.
The [connection states](emulator/connection-states.svg) explain which
OS owns the handles on each [route into a VM](emulator/usb.svg).
The diagrams for [two sign-ins](emulator/event-outcomes.svg),
[a split card reply](emulator/card-chain.svg) and [input handoff](emulator/control-handoff.svg)
follow their own sessions. Keep sequence numbers consistent within
each diagram. When replacing a capture, check the event numbers in
the guide against that specific recording.
The [profile lifecycle](emulator/profile-life.svg) follows the saved
key after its template is gone. Check [interface requirements](emulator/profile-interfaces.svg)
against the applet settings, [PIN and UV](emulator/pin-uv.svg) against
the sign-in events and [build selection](emulator/builds.svg) against
the two backend results. The [storage choices](emulator/library.svg)
show what survives a stop. Follow [a registration](emulator/state.svg)
through two copies and [a failure](emulator/recovery.svg) through the
library, owner and worker checks.
The [control clients](emulator/control-clients.svg) share a running
key. The [event pages](emulator/event-pages.svg) show the boundary
of the 128-row history with a final sequence of 142.
Check the [reconnect times](emulator/reconnect-time.svg) against the
two-cycle CLI report and [repeat sign-in](emulator/retry.svg) against
the recorded decisions. The [test connections](emulator/raw-routes.svg)
show where the wrapper bypasses the OS USB driver. The
[attestation example](emulator/attestation-flow.svg) follows the Ed25519
row from the button profile on both builds.
The [USB diagnostic](emulator/diagnose-usb.svg) follows a listening
owner to the OS that can open the key. [Login evidence](emulator/login-evidence.svg)
shows how to follow a request through to the site’s result.
The [SDK lifecycle](emulator/sdk-ownership.svg) follows the two ways
to obtain a Device. The [SDK sign-in](emulator/sdk-sign-in.svg) uses
the request, prompt, confirmation and response numbers from the same
Native recording as `sdk-response`.
The [two-client handoff](emulator/sdk-handoff.svg) follows the expired
choice in [handoff.ts](../emulator/sdk/input.md#handoff-ts). Check the
[two forks](emulator/fork-counters.svg) against the counters from
the signed replies in `fork-counters.png`.
Edit the labels and paths in the SVGs. Check both book themes at narrow width.

Use a clean `RSK_EMU_HOME`, an isolated USB host and disposable credentials.
Capture the running app on the indicated OS at 1440 × 900 logical pixels, or
940 × 660 for `narrow`. Export the framebuffer at 1×. Check every
screenshot for personal paths, physical keys, PINs and account details
before adding it. Keep the text instructions usable without the images.

| PNG files in `emulator/` | Capture point |
| --- | --- |
| linux-start, linux-online, connected | On Linux ARM64 with a local USB/IP client, create a temporary Native key called trial. Show Input & USB, the connected key in Focus and the actions menu in Workbench |
| native-new | On macOS, capture the device choices before installing the USB client. Keep the footer visible |
| windows-device-manager | Open Properties for the virtual USB composite device. Select Details and Hardware Ids. Include the two default IDs without the computer name or other devices |
| narrow, workspace | Open New virtual key in a small window. In a separate session leave a button key and a display key waiting for input. Select the button key in Workbench |
| registered, denied, success | Run the [local site](../emulator/first-key.md) in Chrome at 950 × 536. Capture the first registration, sign in and out, deny the next request, cancel the chooser if needed and capture the signed-out state. Capture the verified retry |
| assertion, info | Select the localhost assertion with masked hex, then filter for GetInfo |
| gestures, stop-check | Start a temporary Native key with physical gestures. Send one click, two clicks and a 1,500 ms hold. Select the last release, then open the Stop confirmation |
| request-wait, request-denied, previous-error, request-retry | Register on a Native button key with a test client for demo.example. Capture the pending request, denial and reply. Navigate to the previous error and approve a new sign-in |
| piv, continuation | Filter by PIV and FIDO in turn. Keep SELECT and the following commands visible |
| openpgp-aid, management-config, otp-status, oath-empty, vendor-led, rescue-config | Send the [applet commands](../emulator/desktop/exchanges.md#compare-the-applets) on an empty Native key over an isolated USB/IP connection. Search by request number and select its response |
| card-origin, otp | Filter by the first CCID GetInfo request and select the last GET RESPONSE. Switch to the OTP HID configuration request after reading all feature reports |
| input-lease, resume-test, returned | Follow the [two-terminal handoff](../emulator/desktop/handoff.md). Open Actions during the claim and again during the pause. Resume in the desktop and capture the final release |
| handoff | Start a display key, then open the actions menu during a prompt |
| builder | Name a new profile trial. Show Board & USB with all three interfaces enabled and confirm the local save |
| pin-fields, pin-preview, pin-ref | [Create pin.toml](../emulator/profiles.md). Show the PIN policy, review the profile and check the file reference in shared.toml |
| screen-pins, usb-settings, app-led | Open copies of screen.toml, usb.toml and apps.toml. Show the masked PINs, FIDO alone and the applet and LED options |
| source-form | Select strict.toml in New key, expand Device version & build and scroll down to Check prerequisites |
| uv-accepted | Run the local relying party with UV required and pin.toml on a Native button key. After a denial, select the successful assertion and show both flags |
| unlock-display, uv-access, uv-keypad, uv-register, uv-sign-in | On Native with screen.toml, capture the locked screen, empty FIDO keypad and save prompt. On sign-in capture the request for permission and the final hold prompt |
| library | Stop the saved key and keep a separate export alive |
| export-key, import-key | In a private directory, select the stopped alice key. Enter alice.rsk and confirm the private export. After exporting, enter imported and the same path for Import |
| save-snapshot, related | Register alice on the sample site and stop it. Enter enrolled and save the snapshot. Open Related snapshots, select enrolled, add a note and type spare as the copy name |
| restore-target, restore-backup | Create the saved spare copy, use it for a sign-in and stop it. With the related filter still on alice, target spare, confirm and capture the screen before and after the restore |
| reserved | Open the device list while alice is running on a private control path outside normal discovery |
| worker-failed, worker-up | On a disposable Native export without an importer, interrupt only its worker. Capture the fault, restart the worker and show the four events together |
| interrupted, preserved, recovered | In a [throwaway library](../emulator/recovery.md#rehearse-an-interruption-without-a-usb-driver), interrupt the test owner. Enter after-interruption, save the snapshot, inspect its source ID and capture the same key after a clean stop |
| recording, cycle-progress, cycles | Open Tests & recordings on the Native key. Set two cycles, a 3000 ms interval, a 120 s timeout and the reports directory. Capture the form, the first reconnect and the completed series |
| report | Run [two reconnects](../emulator/recordings.md#in-a-terminal) with a 500 ms interval. Open the saved HTML report and select the second cycle-ready event |
| sdk-response | Run [the Python login](../emulator/sdk/python.md#register-and-sign-in) on Native with MacUSBIP. Open the saved HTML report, select usb-response, filter for FIDO and select GetAssertion. Capture through the selected event |
| history-cut | Send 4100 step markers during a fresh export-only recording, stop the key and view the gap in the saved report |
| pw-site, pw-retries | Run the [sign-in](../emulator/sdk/playwright.md) and [retry](../emulator/ci/reports.md) specs together with the local HTML reporter and one retry. Open each test and expand Attachments |
| bad-profile, id | Try a non-hex chip ID in the editor. In a separate run start the Native strict-up build and open Device & build |
| invalid-pin, valid-pin | In Events select the ClientPIN reply for the [rejected PIN](../emulator/verification.md) and the successful verification after the PIN change |
| refusal, difference | Follow [the failed sign-in](../emulator/reproduction.md). Use Open recording on the two stopped Native sessions. Search for denied in the original and confirmed in the changed attempt |
| rejected-reply | In the separate HTML report select the USB response at sequence 19 for request 15. Keep the status code in view |
| screen-save, screen-hold, pair-response | With a Native display key, capture registration and sign-in prompts. Select a successful reply in Events and expand the masked hex view |
| chooser | Start [registration](../emulator/first-key.md) with no imported key. Capture the prompt from Chrome for Testing 161.0.8219.4 on Linux ARM64 in an isolated 1024 × 768 Xvfb display |
| sleeping, after-wake | Run the Native screen board. Wait for backlight zero, then use [Wake](../emulator/desktop/input.md) on the same connection |
| dependent, revision | Open the Native [build editor](../emulator/builds.md). Select the long attestation feature and inspect its required dependency. Enter v0.5.0 in the revision field |

For the terminal images below, replay the indicated lines of local
test output in xterm.js 5.5.0. Keep identifiers from the same
attachment together. The reconnect view groups selected fields from
each status response onto two lines.

| PNG files in `emulator/` | Output source |
| --- | --- |
| mac-usb-report | With the Native key connected, keep its product name, location, manufacturer and USB IDs from `system_profiler SPUSBHostDataType` on macOS 27.3. Omit serial numbers and other devices |
| windows-reader | With Native on Windows and `--wait-pcsc`, keep GetInfo, Smart Card service status, the matching reader name, PIV SELECT and the remaining device count after stop |
| linux-port, mac-reader, windows-pnp | [Linux VHCI inventory](../emulator/install/linux.md), [Mac reader and HID checks](../emulator/install/macos.md) and [Windows PnP classes](../emulator/install/windows.md) during import and cleanup |
| reconnect | Compare [three consecutive states](../emulator/connections.md) of one Native key on macOS |
| cli-demo | Run the [driverless CLI exercise](../emulator/control.md) with Native. Keep the prompt, marker, empty poll and rejected local connect |
| watch-login | Run [watch.mjs](../emulator/api.md#watch-mjs) with the Native key and a Python FIDO client on macOS. Deny a sign-in, mark the retry and approve it. Keep rows 53–69 together with the [sign-in explanation](../emulator/reference/events.md#read-a-sign-in) |
| raw-checks | Follow the [socket tests](../emulator/protocol-tests.md#socket-tests) on Native. Keep the command, selected output and verdict for suites 10, 11 and 34 |
| attestation-rows | Run [check_attestation.py](../emulator/firmware-tests.md#check-attestation-py) with the two build IDs from [self.toml](../emulator/firmware-tests.md#build-once-and-save-both-ids). Capture the Native GetInfo line and all eleven rows |
| linux-otp-check | In the Linux ARM64 VM run [key_status.py](../emulator/troubleshooting.md#key-status-py), GetInfo and OTP status with the FIDO-only profile. Compare with a fresh default Native key after reconnect using reader discovery |
| mac-pcsc-check | On macOS with MacUSBIP run the [reader checks](../emulator/troubleshooting.md#fido-works-but-piv-has-no-reader) on two temporary Native keys, first with default settings and then with --wait-pcsc |
| windows-reopen | On Windows 11 x64 disconnect and reconnect a Native key started with --wait-pcsc. Keep the failed GetInfo at attachment 1 and both successful probes at attachment 2 |
| sdk-login | Run [the Python client test](../emulator/sdk/python.md#register-and-sign-in) on Native and [the TypeScript test](../emulator/sdk/node.md#register-and-sign-in) on Picoem. Keep the command and output through signature verification for each |
| sdk-reconnect | Run [the Node USB test](../emulator/sdk/node.md#test-usb-with-node-alone) with the spec reporter. Include the two results and totals |
| fork-counters | Run [the fork test](../emulator/sdk/state.md#include-a-registration) with Python on Native and TypeScript on Picoem. Keep the registration and all three verified counters per run |
| sdk-reopen | Run [the interface checks](../emulator/sdk/state.md#reopen-after-a-disconnect) with Python on Picoem and TypeScript on Native. Keep both PIV results, the removal check and the attachment numbers |
| revision-conflict | Give the [profile and command line](../emulator/builds.md) different revisions. Capture the launcher error |
| pytest-phases | Run the [two-worker test](../emulator/sdk/pytest.md) and append the artifact count and worker names from the local checker |
