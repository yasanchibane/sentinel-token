<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Hardware

The Waveshare RP2350-One plugs into a USB-A port. Press **BOOT** to
confirm a sign-in. Choose the Touch LCD if you want to check the site
and enter a PIN on the key itself.

<figure class="boards">
  <figure data-board="one">
    <img src="images/rp2350-one.webp" width="216" alt="Waveshare RP2350-One with two buttons and USB-A contacts">
    <figcaption>RP2350-One</figcaption>
  </figure>
  <figure data-board="token2">
    <img src="images/boards/token2-front.webp" width="216" alt="Token2 Pico with two buttons and USB contacts">
    <figcaption>Token2 Pico</figcaption>
  </figure>
  <figure data-board="lcd">
    <picture>
      <source media="(prefers-color-scheme: dark)" srcset="images/boards/touch-lcd-approve.webp">
      <img src="images/boards/touch-lcd-approve-light.webp" width="140" alt="Waveshare RP2350-Touch-LCD-2.8 with a sign-in prompt">
    </picture>
    <figcaption>Touch LCD 2.8</figcaption>
  </figure>
</figure>

<span id="supported-boards"></span>

## Tested boards

Find the exact model and flash size before you [install the firmware](quickstart.md).
Look for the image name at the end of the UF2 filename. The
RP2350-One takes `rs-key-<tag>-default.uf2`.

| Board | Flash | Image |
|---|---|---|
| Waveshare RP2350-One or RP2350-Zero | 4 MiB | `default` |
| Waveshare RP2350-Zero-CM or Seeed XIAO RP2350 | 2 MiB | `2mb` |
| TenStar RP2350-USB | 16 MiB | `16mb` |
| Bitmerse Romu (RP2354A) | 2 MiB | `romu` |
| Token2 Pico | 16 MiB | `token2-pico` |
| Waveshare RP2350-Touch-LCD-2.8 V1 | 16 MiB | `display` |
| Waveshare RP2350-Touch-LCD-2.8 V2 | 16 MiB | [Build for V2](#trusted-display) |

**Updating a key?** Keep the same flash size and `KVMAIN` layout.
Changing either can move the storage boundary and make existing credentials
inaccessible. Check the [memory map](architecture.md#flash-layout) first.

The RP2350-One is the reference board. The default image uses BOOTSEL
and a WS2812 LED on GPIO16. The Zero has a USB-C port. Check the suffix
on that board carefully. The Zero-CM has half the flash of the Zero.

The `2mb` and `16mb` images select a flash layout. For the onboard LED
on the XIAO or TenStar, use the [board presets](#board-settings).
Both use GPIO22. The XIAO also needs power on GPIO23.

## Trusted display

Check the revision printed on the Waveshare RP2350-Touch-LCD-2.8.
Both revisions have a 240 × 320 ST7789 panel, but they use different
touch controllers. With the wrong image, the screen lights up and
ignores taps.

- For **V1** (CST328), use the `display` release or run
  `nix build .#firmware-display`.
- For **V2** (CST3530), run `nix build .#firmware-display-v2`.

The board uses the screen for status and confirmation. GPIO16 drives the
backlight. See [touchscreen setup](guides/display.md#building-and-flashing)
for controller addresses and installation steps.

The [rectangular 2.8](https://www.waveshare.com/wiki/RP2350-Touch-LCD-2.8)
and [round 2.8C](https://www.waveshare.com/RP2350-Touch-LCD-2.8C.htm)
use different panels. RS-Key has no driver for the round ST7701.

## Romu and Token2 Pico

**Bitmerse Romu** uses an active-high capacitive sensor on GPIO20 for
confirmation. Its common-anode RGB LED uses GPIO29 for red, GPIO28 for
green and GPIO27 for blue. The `romu` release and `nix build .#firmware-romu`
keep the 896 KiB KVMAIN layout from the fork that Bitmerse tested with
FIDO2. Check the `rgb_gpio` driver with `rsk hw --transport fido --get`.

[Romu on Crowd Supply](https://www.crowdsupply.com/bitmerse/romu) ·
[Bitmerse's build guide](https://github.com/bitmerse/romu/blob/main/sw/fido2-security-key/README.md)

**Token2 Pico** uses BOOTSEL and the white LED on GPIO25. The `token2-pico`
release and `nix build .#firmware-token2-pico` enable [PIN+](build.md#cargo-features).
The firmware reports the [RS-Key AAGUID](guides/aaguid-metadata.md),
which differs from the one on Token2's factory RS-Key build.

<span id="defaults-and-the-knobs-to-change-them"></span>

## Board settings

RS-Key runs on the Arm cores of the [RP2350 family](https://datasheets.raspberrypi.com/rp2350/rp2350-datasheet.pdf),
including the RP2354 with 2 MiB of flash in the package.
The firmware assumes a 12 MHz crystal and use the RP2350's native USB port.
USB BOOTSEL lets you load the firmware without a programmer. Board settings
cover GPIO 0–29. Using GPIO 30–47 on an RP2350B or RP2354B requires firmware
changes.

Start with a preset under `firmware/boards/` if one matches your board. Pass
its filename without `.toml` as `BOARD`. For example, `seeed-xiao` sets up
the 2 MiB flash, powers the WS2812 through GPIO23 and holds the separate user
LED off. For a custom board, set the flash size and match the presence input
and LED to the wiring. See [Build options](build.md) for the full list.

| Setting | Default | When to change it |
|---|---|---|
| `FLASH_SIZE` | `4M` | Match the flash capacity, up to 16 MiB. The linker derives the firmware and storage layout from it. |
| `KVMAIN` | `1408K` | Use `896K` with `FLASH_SIZE=2M` on boards such as the Seeed XIAO RP2350, Waveshare RP2350-Zero-CM or Romu. Leave at least 1 MiB for firmware. Keep both settings when updating a provisioned key. |
| `LED_KIND` | `ws2812` | `ws2812` for addressable RGB, `gpio` for a plain on/off LED, `pimoroni` for the fixed Pimoroni PWM wiring, `rgb_gpio` for Romu's discrete RGB, or `none` to omit the status LED. |
| `LED_PIN` | `16` | Data GPIO for `ws2812` or output GPIO for `gpio`. |
| `LED_ORDER` | `rgb` | Set `grb` if the addressable LED's red and green are swapped. |
| `LED_POWER_PIN` | `none` | GPIO to hold high for an LED power gate, such as GPIO23 on the Seeed XIAO RP2350. |
| `USR_LED_PIN` | `none` | GPIO of a separate onboard LED to hold off, such as GPIO25 on the Seeed XIAO RP2350. Set `USR_LED_ACTIVE_HIGH=1` for an active-high LED. |
| `MAX_LEDS` | `1` | Compiled capacity of the addressable LED chain, up to 64. Set the active count at runtime. |
| `LED_IDLE_MS`, `LED_PROCESSING_MS`, `LED_TOUCH_MS`, `LED_BOOT_MS` | `500,500`, `50,50`, `1000,100`, `500,500` | `ON,OFF` blink timing per status, in milliseconds, to match a vendor's documented pattern. The touch timing must differ from idle and processing. |
| `PRESENCE_PIN` | `bootsel` | Use BOOTSEL or set the GPIO of a dedicated button or touch sensor. A GPIO input defaults to active-low with a pull-up. |
| `PRESENCE_ACTIVE_HIGH` | `0` | Set `1` for a GPIO button or touch sensor that goes high when pressed. |

```sh
# Seeed XIAO RP2350 and TenStar RP2350-USB presets
nix develop -c env BOARD=seeed-xiao bash scripts/build.sh
nix develop -c env BOARD=tenstar-usb bash scripts/build.sh

# Custom board with 8 MiB flash, a plain LED and an active-high touch sensor
nix develop -c env FLASH_SIZE=8M LED_KIND=gpio LED_PIN=25 \
  PRESENCE_PIN=0 PRESENCE_ACTIVE_HIGH=1 bash scripts/build.sh
```

With LED support compiled in, `rsk hw` can change the pin, driver, wire
order and active LED count. The settings take effect on reboot. The compiled
`MAX_LEDS` caps the active count. See the [LED guide](guides/led.md).

## Adding a board

If the peripherals already have drivers, add a board preset with the flash
size and pin assignments. A peripheral that uses a different protocol or
wiring may need a driver change. Romu's RGB LED is one example. The status
LED is optional, so you can use `LED_KIND=none` while bringing up the rest
of the board.

We welcome pull requests for board presets and drivers. Include a pinout
or schematic reference and what you tested on the board, such as USB boot,
FIDO2 registration and login, presence, and the LED or display.

## Enclosures

Community designs for 3D-printed enclosures are available for several boards.

- **[Waveshare RP2040-One / RP2350-One case](https://www.printables.com/model/1129764-waveshare-rp2040-one-and-rp2350-one-case)**
  by Patrick van der Leer. Sized for the reference board.
- **[RP2350 USB case](https://www.printables.com/model/1248338-rp2350-usb-case)**
  by Vladimir Varzaru (a remix of Patrick's design). A slimmer USB-stick form.
- **[Pico 2 Zero FIDO2 case (RP2350)](https://makerworld.com/en/models/2655625-pico-2-zero-fido2-case-rp2350)**
  on MakerWorld. Fits the RP2350-Zero.
- **[Waveshare RP2350 2.8-inch case](https://makerworld.com/en/models/3204749-waveshare-rp2350-2-8inch-case)**
  by [@cofob](https://cofob.dev/). Designed for RS-Key and recommended for the
  RP2350-Touch-LCD-2.8. PETG is the recommended print material.
- **[Waveshare RP2350 2.8-inch case](https://www.thingiverse.com/thing:7404751)**
  by Mono. Designed for RS-Key on the RP2350-Touch-LCD-2.8.

See each model page for its license.

## What the hardware does not give you

RS-Key uses the microcontroller's own OTP and Secure Boot for production
hardening. The threat model excludes lab attacks such as decapping,
microprobing, advanced fault injection and power or EM side channels. See
[Production setup](production.md), the [threat model](threat-model.md) and
[limitations](limitations.md).
