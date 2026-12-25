# Quick start

Allow about ten minutes to turn a board into a USB security key and
register your first passkey. Use the [web flasher](#0-easy-way-use-the-web-flasher)
or [download a firmware image](#1-get-the-firmware) to flash manually.

> **Start with a test account.** This experimental firmware has had no
> security audit. The board lacks a secure element. Only use credentials
> you can afford to lose. Read the [threat model](threat-model.md) before
> using real credentials.

```mermaid
flowchart TD
    a["download rs-key-&lt;version&gt;-default.uf2<br/>(or build it yourself)"] --> c["hold BOOT, plug in"]
    c --> d["flash: drag-and-drop or picotool load"]
    d --> e["board reboots, enumerates over USB"]
    e --> f["set PIN, enroll a passkey / ssh key"]
```

## What you need

- An RP2350 board with USB. The Waveshare RP2350-One is the tested example.
- A USB cable.

You only need a toolchain to build from source. Without a board, use
the [emulator](testing.md#without-a-board--the-emulator) to run the same
applets and protocol suites. Add `--display` to try Approve and Deny with
a mouse on the virtual touchscreen.

## 0. Easy way: use the web flasher

Open the [RS-Key Web Flasher](https://flash.rskey.dev/) in a desktop
Chromium browser such as Chrome or Edge. It can download, verify, sign
and flash the firmware. After flashing, [set a PIN](#3-set-a-pin-recommended).

## 1. Get the firmware

Choose a file from the [latest release](https://github.com/TheMaxMur/RS-Key/releases/latest).
Most 4 MB boards use `rs-key-<version>-default.uf2`. Check the board
and flash size before downloading.

| Board | Firmware |
|---|---|
| Token2 Pico with PIN+ | `token2-pico` |
| Bitmerse Romu | `romu` |
| Other flash sizes or a touchscreen | `2mb`, `16mb` or `display` |

The [release guide](releases.md) lists all images and explains how to
verify the cosign signature and reproduce the build. Every published image
uses physical presence for FIDO registration and sign-in prompts. On a
standard board, press BOOTSEL when prompted.

<details>
<summary>Or build it yourself</summary>

The [Nix](https://nixos.org/download/) development shell requires flakes
and supplies the toolchain, `picotool` and host tools. For a manual setup,
install rustup, run `rustup target add thumbv8m.main-none-eabihf` and
install picotool ≥ 2.0 and the Python dependencies from `flake.nix`.

```sh
nix develop                                  # first run downloads the toolchain
bash scripts/build.sh
cp target/trustzone/combined.uf2 firmware.uf2
```

The builder embeds the partition table that keeps the USB
bootloader out of the key's storage. `nix build .#firmware` includes the same
step ([build.md](build.md#the-partition-table)).

Set `PRESENCE_PIN=<gpio>` to use a dedicated button. For automated tests
or a test board you cannot reach, add `--features no-touch`. See the
[build options](build.md).

</details>

## 2. Flash

1. Hold **BOOT** while connecting the board, or hold BOOT and tap RESET.
   Look for the `RP2350` drive.
2. Choose **one** method below. Substitute the `.uf2` from step 1 for
   `firmware.uf2` where shown.

   - **Copy the file.** Run `cp firmware.uf2 /Volumes/RP2350/` on macOS
     or copy the file to the mounted drive on Linux.
   - **Use picotool.** This verifies the write and bypasses the mass-storage
     layer for a more reliable transfer. Run
     `picotool load -v firmware.uf2 && picotool reboot`.
   - **Verify a release with `rsk flash`.** Put `SHA256SUMS` and
     `SHA256SUMS.sigstore.json` from the same release beside the image.

     ```sh
     rsk flash rs-key-<version>-default.uf2
     ```

     The tool checks the signature with [cosign](https://docs.sigstore.dev/),
     verifies the checksum and, if the GitHub CLI is installed, checks build
     provenance. Only then does it run `picotool`. See
     [Verifying a download](supply-chain.md#verifying-a-download).

3. Wait for the board to reboot and appear as `RS-Key Security Key`.
   Its default VID:PID is `0x1209:0xF1D2` from pid.codes. The PC/SC
   reader name contains "RS-Key". For automatic recognition by `ykman`
   and Yubico Authenticator, build the optional
   [`VIDPID=Yubikey5` variant](build.md).

**If the drive is missing or the copy fails**, use `picotool load`.
It talks directly to the boot ROM over PICOBOOT. The `RP2350` drive
emulates FAT and accepts only UF2 blocks. Resource-fork sidecars and
Spotlight on macOS, buffered or reordered writes, or the board rebooting
on the last block can cause a copy error or a silent failure.

### Check the board from a terminal

Use the host tools from the development shell or `tools/`. On Linux,
FIDO needs udev rules. OpenPGP, PIV and OATH over CCID also require
`pcscd` and a polkit rule. See [Linux setup](linux.md).

```sh
rsk status        # FIDO getInfo + secure-boot + backup state, over USB
ykman info        # needs the opt-in VIDPID=Yubikey5 build: YubiKey 5A, firmware 5.8.0, 6 apps
```

### Check the board in PicoForge

[PicoForge](https://github.com/librekeys/picoforge) shows the identity,
firmware build, FIDO2 information, storage use, LED settings and boot
mode. It also manages passkeys, PIV, OpenPGP, OTP slots, the audit
journal, backup, soft-lock and attestation.

The librekeys project releases PicoForge independently. It writes the
same `phy` record as `rsk hw` through the interface in
[protocol.md §11](protocol.md#11-integration-notes-for-picoforge).

![PicoForge Device Overview showing RS-Key v0.5.0, storage usage, FIDO2 PIN status, LED settings and boot mode](images/picoforge-overview.webp)

The example key already has a PIN and uses the optional `Yubikey5` USB identity
(`1050:0407`). A new board with the default build shows `1209:F1D2` and no PIN.
Step 3 covers PIN setup. Before changing the boot mode, read the
[production setup guide](production.md). Some steps are irreversible.

## 3. Set a PIN (recommended)

```sh
rsk fido set-pin
```

Your browser can also set a PIN when you register your first passkey.
Browsers and `ssh-keygen` ask for it during enrollment. After 8 wrong
attempts, the PIN stays locked until a reset.

## 4. Enroll something

**Passkey.** Visit a WebAuthn site such as [webauthn.io](https://webauthn.io).
Register a security key and press the button when the LED prompts you.

**SSH key**

```sh
ssh-keygen -t ed25519-sk -f ~/.ssh/id_ed25519_sk    # touch twice, enter PIN
ssh-copy-id -i ~/.ssh/id_ed25519_sk you@server
ssh -i ~/.ssh/id_ed25519_sk you@server              # one touch to log in
```

Copy `id_ed25519_sk` to each machine you use for SSH. It contains a
handle that requires the board to work.

> macOS note: Apple's `/usr/bin/ssh` has no FIDO support. Use Homebrew
> OpenSSH (`brew install openssh`, then the absolute path
> `/opt/homebrew/opt/openssh/bin/ssh` or put it first in `PATH`).
> Details: [guides/ssh.md](guides/ssh.md).

## 5. Back up your identity (optional but wise)

> **Keep the words private.** Anyone with them can restore your identity
> on another board. Record them before finalizing the backup.

```sh
rsk backup export --scheme bip39          # 24 words, write them down
rsk backup finalize                       # seals the export window
```

Use `rsk backup restore` on a fresh board to recover the deterministic
FIDO identity used for ssh-sk logins and 2FA registrations. Resident
passkeys, OpenPGP keys and PIV keys require separate recovery. See the
[seed backup guide](guides/seed-backup.md).

## Where next

- [Feature guides](guides/fido2.md) cover OpenPGP with gpg, PIV, OATH,
  OTP slots, soft-lock and LED colors.
- Read [production setup](production.md) in full before enabling Secure
  Boot or writing the OTP master key. Fuse writes are irreversible.
- Review the [threat model](threat-model.md) and its limits.
