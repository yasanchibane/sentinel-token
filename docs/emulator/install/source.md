<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Build from source

<a id="build-the-application"></a>To test a sign-in on your computer,
build **Native**. It runs the applets on your CPU. One executable opens
the desktop and handles CLI commands. You can check it before installing
a USB/IP driver.

Build the application from [rsk-emu](https://github.com/RS-Key/rsk-emu).
Cargo fetches the pinned RS-Key firmware sources. If you already have
the app and want to test firmware changes, [build a device profile](../builds.md)
without rebuilding the desktop.

For a CI worker, [verify the package away from the checkout](#test-away-from-the-checkout)
under the job account. Run the Native probe first and the Picoem probe
if you need the [two-backend job](../ci.md#run-both-backends). That job
also needs the [pytest plugin](../sdk/pytest.md#install-the-plugin).

## Choose what to include

| What you want to test | How to build it |
| --- | --- |
| Applets, desktop and CLI | [Prepare the host](#prepare-the-checkout), then [build with Cargo](#build-with-cargo) |
| The firmware, boot ROM and peripherals | [Include Picoem](#include-picoem) with `cargo emu` |
| Both boards on Linux or macOS with Nix | [Build the pinned emulator and firmware](#build-with-nix) |
| The app with uncommitted firmware changes | [Use two checkouts](#use-two-checkouts) |
| A custom ELF for one or both boards | [Supply your own images](#custom-images) |
| A display UF2 in a browser | [Build the web page](../web.md) with `cargo emu web` |

[![Cargo builds rsk-emu from the emulator and pinned firmware sources. Picoem also needs a boot ROM and board images.](../../images/emulator/compile.svg)](../../images/emulator/compile.svg)

## Prepare the checkout

Install Git and [current stable Rust](https://rust-lang.org/tools/install/).
Choose the tools for the machine that will run the emulator.

| Host | Build tools |
| --- | --- |
| [Linux](linux.md#build-from-source) | C compiler and linker, pkg-config, udev and PC/SC development headers |
| [macOS](macos.md#build-from-source) | Xcode Command Line Tools. Run `xcode-select --install` if needed |
| [Windows x64](windows.md#build-from-source) | Visual Studio **Desktop development with C++**, x64 MSVC tools and Windows SDK. Use Developer PowerShell |

On Debian and Ubuntu, install the host dependencies with this command.

```sh
sudo apt install git build-essential pkg-config libudev-dev libpcsclite-dev
```

Open a terminal in your `rsk-emu` checkout or clone it first.

```sh
git clone https://github.com/RS-Key/rsk-emu.git
cd rsk-emu
```

## Build with Cargo

For Native, `cargo build --release --locked` puts the executable in
`target/release`. The examples below also put it on PATH for this shell.
They specify the host target so separate builds can share a target directory.

### Linux and macOS

```sh
host=$(rustc --print host-tuple)
cargo build --release --locked --target "$host"
export PATH="$PWD/target/$host/release:$PATH"
command -v rsk-emu
rsk-emu --version
```

### Windows x64

```powershell
cargo build --release --locked --target x86_64-pc-windows-msvc
$env:Path = "$PWD\target\x86_64-pc-windows-msvc\release;$env:Path"
Get-Command rsk-emu
rsk-emu --version
```

Check that the reported path points into the release directory you just
built. If you set `CARGO_TARGET_DIR`, use it in place of `target`.
The PATH change lasts for this terminal session. Continue to
[test the executable](#test-away-from-the-checkout).

## Include Picoem

For a button and a touchscreen with both backends, run `cargo emu`
in `rsk-emu`. To build on two machines or check each step separately,
use the three commands below instead.

Install the Rust target `thumbv8m.main-none-eabihf`, Arm GNU Toolchain
(GCC, objcopy and nm), flip-link, rust-lld and picotool. Keep them on PATH.
The firmware layout checks use Rust 1.99.1.

```sh
cargo emu doctor
cargo emu images
cargo emu host
```

The second command builds both combined TrustZone images from the
pinned firmware. For a host-only machine, copy the complete
`target/rsk-emu/images` directory from a build with the same pins.
Keep `button.elf`, `display.elf` and `inputs.json` together.
Run just `cargo emu host` on that machine.

The host step checks the images and the boot ROM from the locked Picoem
source. It records the revisions and hashes in `target/rsk-emu/build.json`.
Keep the licenses with the package. Run the new executable from
`target/rsk-emu`, including the `.exe` suffix on Windows.

```sh
./target/rsk-emu/rsk-emu doctor --export-only --json
```

On Windows use `.\target\rsk-emu\rsk-emu.exe doctor --export-only --json`. Expect
`native`, `picoem`, `display_image` and `bootrom` to be true. Next,
[test the executable](#test-away-from-the-checkout).

## Use two checkouts

To compile the desktop against local changes in the firmware crates,
place [RS-Key](https://github.com/RS-Key/RS-Key) beside `rsk-emu`.
Run these commands from `rsk-emu` with Cargo 1.97 or later.

```sh
cargo emu local
cargo build --config .cargo/local-rs-key.toml --release --workspace --locked
```

The local build uses `target/local/Cargo.lock`. Run `cargo emu local`
again when dependencies change. To return to the pinned firmware, run
`cargo build --release --locked` without the extra config.
See [other directory layouts](https://github.com/RS-Key/rsk-emu/blob/main/CONTRIBUTING.md#work-with-a-second-checkout)
or [run the firmware suites](../../testing.md#test-a-local-firmware-checkout).

## Custom images

To boot an ELF once, use [`--image`](../builds.md#pin-the-result)
with an emulator that has the boot ROM. To embed your own images in the
executable, set these absolute paths before building `rsk-emu`.
Rebuild when you change a file or path.

| Variable | File | Field in `rsk-emu doctor` |
| --- | --- | --- |
| `RSK_EMU_ROM` | RP2350 boot ROM shared by both boards | `bootrom` |
| `RSK_EMU_ELF` | Combined button firmware | `picoem` |
| `RSK_EMU_DISPLAY_ELF` | Combined touchscreen firmware | `display_image` |

### Get the matching boot ROM

In `rsk-emu`, look up `rp2350-emu` under `[workspace.dependencies]` in
[Cargo.toml](https://github.com/RS-Key/rsk-emu/blob/main/Cargo.toml).
Use its `rev` for the second command if it differs from this example.

```sh
git clone --no-checkout https://github.com/RS-Key/picoem.git target/picoem
git -C target/picoem checkout --detach bf7a66e6ed2ae3bc04dd06aaa8acdb40505bf6ed
```

Compare the calculated SHA-256 with the value in the sibling
`.sha256` file. Stop if they differ. Keep `LICENSE.TXT` with the ROM
when preparing a package.

**Linux and macOS**

```sh
rom="$PWD/target/picoem/roms/rp2350/bootrom-combined.bin"
shasum -a 256 "$rom"
cat "$rom.sha256"
```

On Linux you can also use `sha256sum "$rom"`.

**Windows PowerShell**

```powershell
$rom = "$PWD\target\picoem\roms\rp2350\bootrom-combined.bin"
Get-FileHash $rom -Algorithm SHA256
Get-Content "$rom.sha256"
```

### Build the board images

For the pinned firmware, run `cargo emu images` in `rsk-emu`. To build
your own version, start a separate shell in the [RS-Key firmware repository](https://github.com/RS-Key/RS-Key).
On Linux or macOS, use the [firmware development shell](../../build.md) to build both boards.

```sh
nix develop
RSK_TZ_OUT="$PWD/target/emu-button" bash scripts/build.sh
FLASH_SIZE=16M LED_KIND=none RSK_TZ_OUT="$PWD/target/emu-display" \
  bash scripts/build.sh --features display
```

Keep the two builds separate. Each produces a combined TrustZone ELF.
Return to the `rsk-emu` terminal and use the absolute paths to the files
you built in place of the defaults below. On Windows, copy the files to
the host first.

| Board | Default path in `rsk-emu` | Custom path in `RS-Key` |
| --- | --- | --- |
| Button | `target/rsk-emu/images/button.elf` | `target/emu-button/combined.elf` |
| Touchscreen | `target/rsk-emu/images/display.elf` | `target/emu-display/combined.elf` |

Keep test images built with `no-touch` separate. They can approve
registration before you press the button. [Check manual presence](../backends.md#check-a-button-build-before-testing-refusal)
before testing refusal.

### Embed the files

Use the terminal where you checked the ROM. For a button-only Picoem
build, omit the last line. Clear any previous display path with
`unset RSK_EMU_DISPLAY_ELF` in Bash or
`$env:RSK_EMU_DISPLAY_ELF = $null` in PowerShell.

**Linux and macOS**

```sh
export RSK_EMU_ROM="$rom"
export RSK_EMU_ELF="$PWD/target/rsk-emu/images/button.elf"
export RSK_EMU_DISPLAY_ELF="$PWD/target/rsk-emu/images/display.elf"
```

**Windows PowerShell**

```powershell
$env:RSK_EMU_ROM = $rom
$env:RSK_EMU_ELF = "$PWD\target\rsk-emu\images\button.elf"
$env:RSK_EMU_DISPLAY_ELF = "$PWD\target\rsk-emu\images\display.elf"
```

Now [build with Cargo](#build-with-cargo) in that terminal.
Use `cargo build` directly for custom images. The `cargo emu host`
command checks the images against `inputs.json` from `cargo emu images`.

## Build with Nix

On Linux or macOS, enable flakes and run the following in a directory
where Nix can create `result`. The [RS-Key flake](https://github.com/RS-Key/RS-Key/blob/main/flake.nix)
fetches its pinned `rsk-emu` revision and supplies both firmware images
and the matching boot ROM.

```sh
nix build github:RS-Key/RS-Key#rsk-emu
export PATH="$PWD/result/bin:$PATH"
rsk-emu --version
```

The executable in `result/bin` and the [macOS app bundle](macos.md#use-nix)
refer to the Nix store. Keep the build result on that machine.

## Verify a release package

Check which repository published the download. For files from a
[firmware release](https://github.com/RS-Key/RS-Key/releases), use the
manifest, signing identity and `docs/supply-chain.md` from that firmware
tag. For example, [v0.5.0](https://github.com/RS-Key/RS-Key/releases/tag/v0.5.0)
ships firmware and verification files only. Its
[verification guide](https://github.com/RS-Key/RS-Key/blob/v0.5.0/docs/supply-chain.md)
covers the older signature filename.

For a package from [rsk-emu releases](https://github.com/RS-Key/rsk-emu/releases),
download `SHA256SUMS`, `SHA256SUMS.sigstore.json` and
`rsk-emu-vX.Y.Z.intoto.jsonl` from the same release into the package
directory. Use a checkout of the matching emulator tag that you have
verified against a trusted maintainer key. Install Python 3.11 or later,
cosign and the GitHub CLI.

Run this from that checkout. Substitute the numeric version, the full
**emulator** commit and the path to the downloaded package.

```sh
python3 packaging/release.py --version X.Y.Z --revision COMMIT verify-download PATH
```

The verifier checks the signing identity, repository and tag, the package
digest against the signed inventory, and provenance against the emulator
commit and reusable workflow. Stop on any failure.

The [build workflow](https://github.com/RS-Key/rsk-emu/blob/main/.github/workflows/release-build.yml)
verifies the tag and dispatches the [package jobs](https://github.com/RS-Key/rsk-emu/blob/main/.github/workflows/release-packages.yml).
A separate job validates the complete unsigned set before signing it.
The publication job checks the signed set and tag again before creating a
single release. A failed platform stops publication.

The OS may warn about the publisher. These packages have no RPM or
Arch signing key, Apple notarization or Windows Authenticode signature.

To check the installed build, open the platform’s CycloneDX SBOM.
It identifies the emulator, firmware and Picoem commits and includes
SHA-256 digests for the executable, both images, boot ROM and license files.
Run `rsk-emu doctor --json --export-only` and compare `source_hash`
and `worker_hash` with `rs-key:source_sha256` and `rs-key:worker_sha256`
for that platform. These are digests of embedded archives. Packaging can
change the digests across platforms.

## Package the executable

Run the packaging helpers from the root of `rsk-emu`.

**Linux.** For a portable archive, set all three image variables in a
shell with the distribution's Rust toolchain, binutils and the host
dependencies above. Build outside the Nix shell on the oldest glibc
version you intend to support.

```sh
bash scripts/package_linux.sh
```

The script builds for Linux x86-64 or ARM64, checks the executable with
`readelf` and `ldd`, and rejects missing libraries and Nix store paths.
It prints the SHA-256 of the archive. By default the archive lands in
`target/linux-package/` as `rsk-emu-<host>.tar.gz`. If you set
`CARGO_TARGET_DIR`, look there instead. The archive contains `rsk-emu`
and `LICENSE`. The target system still needs the
[Linux runtime libraries](linux.md#set-up-usbip).

**macOS.** Use the Cargo release executable for a Mac with the same
architecture. [Install it on PATH](macos.md#build-from-source). Cargo
produces a command-line executable that also opens the desktop.

**Windows x64.** Copy the release `rsk-emu.exe` to a new folder. With
Python 3 you can stage that folder from the checkout using the helper.

```powershell
$release = "target\x86_64-pc-windows-msvc\release"
python scripts\package_windows.py $release .\rsk-emu-windows
```

The destination must be new. The helper copies the executable as built.
It does not add firmware or install the USB driver.

## Test away from the checkout

Use a fresh terminal for the test if you already have active keys.
Put the executable you want to check first on PATH. For an archive,
extract it and select the extracted directory. Change to a temporary
directory and give the test its own key library.

**Linux and macOS**

```sh
cd "$(mktemp -d)"
export RSK_EMU_HOME="$PWD/keys"
command -v rsk-emu
```

**Windows PowerShell**

```powershell
$probe = Join-Path $env:TEMP (New-Guid)
New-Item -ItemType Directory -Path $probe | Out-Null
Set-Location $probe
$env:RSK_EMU_HOME = "$PWD\keys"
Get-Command rsk-emu
```

The remaining commands work in either shell. Check the build first.

```sh
rsk-emu --version
rsk-emu doctor
```

In the JSON, expect `native` to be true. `picoem` and `display_image`
report which ELFs are embedded. `bootrom` can also be true when the
original Picoem dependency checkout is still on disk. To test portability,
repeat on a machine without the build tree or its Cargo cache.

**Native.** Start a temporary key without importing it into the OS.

```sh
rsk-emu doctor --backend native --export-only
rsk-emu start --backend native --export-only --name probe
rsk-emu status probe
rsk-emu stop probe
```

**Picoem button.** If the build includes Picoem, repeat with the
embedded button firmware.

```sh
rsk-emu doctor --backend picoem --export-only
rsk-emu start --backend picoem --export-only --name probe
rsk-emu status probe
rsk-emu stop probe
```

For either button key, look for `"listening":true` in the status.
With no USB consumer, `"usb":false` and `"ready":false` are expected.

**Picoem touchscreen.** Check the panel before stopping the key.

```sh
rsk-emu start --backend picoem --board display --export-only --name probe
rsk-emu panel probe
```

The firmware can still be starting when the command returns. Repeat
`rsk-emu panel probe` until `input_ready` is true. The fresh key waits
for [onboarding](../desktop/input.md#touchscreen).

```sh
rsk-emu stop probe
rsk-emu list
```

The test library should now report `[]`. Close the test terminal to
restore your usual library. To connect a key to applications, follow
the host instructions for [Linux](linux.md), [macOS](macos.md) or
[Windows](windows.md).

## Troubleshooting

| Symptom | What to check |
| --- | --- |
| Cargo targets `thumbv8m` or requests TrustZone link inputs | Run Cargo from the `rsk-emu` root. Check `CARGO_BUILD_TARGET` and specify your [host target](#build-with-cargo). |
| `read firmware resource` during compilation | Check that each exported path is absolute and points to a readable file. Unset unused variables. An empty string still counts as a path. |
| `no bundled firmware` | Check which executable runs, then check the ELF for the selected board. The touchscreen needs its own image. |
| A board starts with `--export-only` but local attachment fails | Check `host` in `doctor` and the USB/IP client and permissions for your OS. |
| The Linux packaging script prints a Nix store path | Build again with a system toolchain in a new `CARGO_TARGET_DIR` outside the Nix shell. |
