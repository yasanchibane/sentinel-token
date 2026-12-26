<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Answer a prompt

Check the selected key in **Focus** or the [Workbench sidebar](workspace.md#work-with-two-keys).
The display faces forward and button boards face up. Click **Rotate**
or press **R** to inspect the model. Drag to turn it. Flick to keep it
turning and grab it again to stop. **Lock** or
**Escape** returns to the front. Open **Board view** with the **…** button
next to **Rotate**. It offers a rear view, zoom and **Fit**. The rear view and rotation both disable input.
Turn off **Interface animations and rotation inertia** in **Settings →
Appearance** to stop on release and keep the desktop lights steady.

## Button

Register once on the [local site](../first-key.md), then start a
sign-in. Compare the [idle workspace](../first-key.md#open-a-key) with
the controls that appear below the board during a request.

[![Focus with a pending GetAssertion on a button key and the Press BOOT and Deny controls](../../images/emulator/focus-button.png)](../../images/emulator/focus-button.png)

The selected key here is named `button-lab`. Click its outlined BOOT
switch, choose **Press BOOT** below it or press **Space** with
shortcuts enabled. Check the key name first if more than one key
is waiting.

Choose **Inspect request** to open the event list. Check the
operation and relying party on the corresponding request before
answering. Answer once and wait for
the application. To test a refusal on Native, choose **Deny** and
[follow the response](events.md#after-deny). On a Picoem button key,
cancel in the client or wait for its deadline. Run
`rsk-emu capabilities alice` to check whether `deny` is available.

| How you start the button key | What to expect |
| --- | --- |
| Default, manual presence | The key waits for an answer when the client requests presence |
| **Confirm presence automatically** or `--auto` | The owner answers button requests automatically. Use manual presence to test a refusal |
| `--auto --auto-touch-ms 500` | The owner waits half a second before answering. The firmware deadline keeps running |
| **Enable physical button gestures** or `--free-button` | You can click or hold the idle button, even without a prompt |

If the application signed in before you could answer, [check the
build and presence setting](../backends.md#check-a-button-build-before-testing-refusal).
**User present** (UP) means the authenticator accepted presence.
An automatic answer can set it. **User verified** (UV) records a
separate verification. A touch alone need not set UV. Check the
[signed result](../verification.md) at the site.

## Click, double-click and hold

Use physical gestures when you want to test the button itself.
Start a temporary key with an unused name and a local USB connection.

```sh
rsk-emu start --name alice --free-button
```

In **Focus** or **Workbench → Board**, try **Click BOOT** or **Hold**. While
the key is waiting for presence these controls are disabled. Use the
prompt above them. To control timing from a terminal, send the same
gestures by name.

```sh
rsk-emu button click --name alice
rsk-emu button click --name alice --count 2 --interval 200
rsk-emu button hold --name alice --duration 1500
```

[![Physical button controls and four pairs of button events. Selected event 39 shows down changing from true to false](../../images/emulator/gestures.png)](../../images/emulator/gestures.png)

Each press and release made a pair of rows. **#32–#33** show one
click, **#34–#37** show two, and
**#38–#39** show the hold. Subtract the timestamps for the last pair.
The measured interval was 5,935 − 4,426 = **1,509 ms** for a requested
1,500 ms. The final row shows `down` returning to `false`.

**Only one button event in the terminal?** On this Mac the first 31
events included card reader traffic. The first page ended at **#32**,
halfway through the click. Running `rsk-emu events alice --after 32`
returned the other seven rows. Use the [last sequence number on your
page](../reference/events.md#subscribe-before-triggering-the-application)
as the cursor.

Duration and interval use milliseconds. Native measures host time.
Picoem counts a pulse on the virtual board clock and waits between
pulses on the host. A delivered gesture only confirms button activity.
Check the response in your application too.

If `button click` reports `key is disconnected`, check for an attached
USB consumer. A listening export alone is insufficient. Stop the
practice key with `rsk-emu stop alice`.

## Button board and LED

On a waiting key you can press the highlighted BOOT switch on the
model. **Space** answers a matching presence request on the selected
button key when shortcuts are enabled and the desktop has focus.
A free button gesture requires **Enable physical button gestures**.

Choose **Board view → Token2 Pico** for the narrow board with a
white indicator. The back identifies the white LED on GPIO25 and
the RGB LED on GPIO22. **RP2350-One** has a color indicator.
On either model, click **BOOT** on the left. The right switch
(**MODE** or **RESET**) has no action in the emulator.
Choosing a model changes the artwork only.

On the RP2350-One, use the rear view to inspect the solder pads.
The right column runs from GND at the top through GPIO25 to GPIO17.
The three debug pads read CLK, GND and DIO from left to right.
The edge pin numbers are on the front.

[![Token2 Pico unlocked for inspection](../../images/emulator/token2-rotate.png)](../../images/emulator/token2-rotate.png)

**LED** previews Idle, Processing, Touch and Boot for this session.
The preview uses desktop observations and does not read the LED pin.
Touch reserves a color and has a minimum brightness of 8. To set
idle brightness on a new key, use **Device profile → Apps & LED**
with CCID enabled.

[![Touch preview on RP2350-One with a reserved color, brightness and effect](../../images/emulator/board-led.png)](../../images/emulator/board-led.png)

## Touchscreen

Choose **Touch LCD 2.8″** in **New key → Device**. The preview shows
the firmware splash until the first complete, interactive frame. What you see in
**Focus** or **Workbench → Board** is the 240 × 320 firmware
framebuffer. Select **Screen only** to hide the housing. The desktop maps
each touch to a pixel in the displayed frame and sends it on pointer down.
Keep the pointer inside the screen to hold that point. Leaving the screen,
switching keys or losing focus ends the hold. A tap already sent to the
key can still take effect.

[![Focus with a live firmware screen](../../images/emulator/focus-display.png)](../../images/emulator/focus-display.png)

![Protect device menus offers Set device PIN or Continue without PIN](../../images/display-onboard.png)

**First boot.** Choose **Continue without PIN** for a disposable demo.
If you set a device PIN, use **Unlock menus** to browse the key. Once USB
is ready, FIDO requests work while the menus are locked. The FIDO PIN
is separate.

**Permissions.** If the client requests a token, check the permissions.
Tap **Allow** for a sign-in request alone. Other permissions require a
hold. The key asks you to confirm the sign-in separately.

[![The firmware asks to save a new passkey for localhost and offers Cancel or Save](../../images/emulator/screen-save.png)](../../images/emulator/screen-save.png)

**Registration.** On a connected key, check the domain and tap **Save**
once. Wait for the site to accept the credential before starting a
sign-in.

[![The localhost sign-in screen offers Deny and Hold to approve](../../images/emulator/screen-hold.png)](../../images/emulator/screen-hold.png)

**Sign-in.** Check the domain again. Keep the pointer down on
**Hold to approve** for the required time, then lift. The desktop renews a held contact
for up to ten seconds while the same prompt remains active.
Follow the fill on the button. Lifting early or sliding off the button
cancels the hold. A completed hold cannot carry over to another prompt.
Wait for the next screen before tapping again.

## Distinguish a sleeping panel from a lost connection

[![The Native screen is black while the USB export is still attached on attachment 1](../../images/emulator/sleeping.png)](../../images/emulator/sleeping.png)

Read the header before pressing anything. Here the USB export still
has **Attachment 1**. Run `rsk-emu panel default`, substituting your
key's name. If the panel is asleep, press **Wake** once or run
`rsk-emu wake default`. Read the panel again.

[![After one wake pulse the firmware shows Ready and USB connected, still on attachment 1](../../images/emulator/after-wake.png)](../../images/emulator/after-wake.png)

| Field | Asleep in this Native run | After Wake |
| --- | --- | --- |
| `sleeping` | `"true"` | `"false"` |
| `backlight` | `"0"` | `"255"` |
| USB attachment | 1 | 1 |

**Wake** sends a physical pulse. A second pulse on the lit Native
screen put it back to sleep. In automation compare `sleeping` as a
string. Python treats even `"false"` as truthy. Wait for the boolean
`input_ready` to be `true` before sending a touch.

If the screen is lit but USB is unavailable, [check onboarding](../troubleshooting.md).
After a disconnect, new prompt or takeover, [read the current prompt
again](../sdk/input.md) before sending input.
