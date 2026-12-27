# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors

{
  pkgs,
  toolchain,
  nixpkgs,
  ccidOverlay,
  revision ? null,
  emulatorSource,
  firmware,
}:
let
  inherit (pkgs) lib;
  darwin = pkgs.stdenv.hostPlatform.isDarwin;
  host = pkgs.stdenv.hostPlatform.rust.rustcTarget;
  emu = builtins.fromTOML (builtins.readFile (emulatorSource + "/Cargo.toml"));
  # A flake snapshot carries no Git tags. Only the empty Unreleased section
  # immediately followed by a numbered release supplies a package version.
  sections = lib.splitString "\n## [" (builtins.readFile (emulatorSource + "/CHANGELOG.md"));
  released =
    if
      revision != null
      && builtins.length sections >= 3
      && lib.trim (builtins.elemAt sections 1) == "Unreleased]"
    then
      builtins.match "([0-9]+[.][0-9]+[.][0-9]+)] - .*" (
        builtins.head (lib.splitString "\n" (builtins.elemAt sections 2))
      )
    else
      null;
  version = if released == null then "0.0.0-dev" else builtins.head released;
  picoem = pkgs.fetchgit {
    url = emu.workspace.dependencies.rp2350-emu.git;
    inherit (emu.workspace.dependencies.rp2350-emu) rev;
    hash = "sha256-b3kHFZgFBqP+jqCDan/Km+So4rGaLyEOaQv2ZA5nEUM=";
  };
  # Path overrides have no source field. Keep the rest of the locked graph intact.
  localLock = lib.concatStringsSep "\n" (
    lib.filter (line: !(lib.hasPrefix "source = \"git+https://github.com/RS-Key/RS-Key?" line))
      (lib.splitString "\n" (builtins.readFile (emulatorSource + "/Cargo.lock")))
  );
  vendor = pkgs.rustPlatform.importCargoLock {
    lockFileContents = localLock;
    outputHashes = {
      "embassy-futures-0.1.2" = firmware.embassyHash;
      "rp2350-emu-0.2.6" = picoem.outputHash;
    };
  };
  mkDevice =
    features:
    pkgs.stdenv.mkDerivation {
      pname = "rsk-emu";
      inherit version;
      RSK_RELEASE_VERSION = version;
      boardSource = lib.fileset.toSource {
        root = ../.;
        fileset = lib.fileset.unions [
          ../Cargo.toml
          ../Cargo.lock
          ../crates
          ../third_party
          ../firmware
          ../scripts/build
          ../.cargo
          ../rsk-wipe
          ../LICENSE
        ];
      };
      src = emulatorSource;
      postUnpack = ''
        cp -R "$boardSource" RS-Key
        chmod -R u+w "$sourceRoot"
        cp ${pkgs.writeText "Cargo.lock" localLock} "$sourceRoot/Cargo.lock"
        mkdir -p "$sourceRoot/target/local"
        cp "$sourceRoot/Cargo.lock" "$sourceRoot/target/local/Cargo.lock"
      '';
      cargoDeps = vendor;
      nativeBuildInputs = [
        pkgs.rustPlatform.cargoSetupHook
        toolchain
        pkgs.pkg-config
        pkgs.removeReferencesTo
      ]
      ++ lib.optional (!darwin) pkgs.patchelf;
      RSK_SOURCE_REVISION = emulatorSource.rev or "unknown";
      RSK_FIRMWARE_REVISION = if revision == null then "unknown" else revision;
      RSK_EMU_ELF = "${elf}/firmware.elf";
      RSK_EMU_DISPLAY_ELF = "${testFirmware firmware.packages.firmware-display}/firmware-display.elf";
      RSK_EMU_ROM = "${picoem}/roms/rp2350/bootrom-combined.bin";
      buildInputs = lib.optionals (!darwin) [
        pkgs.udev
        pkgs.pcsclite
      ];
      # Panic locations must not pull the compiler and its manuals into the image.
      postFixup = lib.optionalString (!darwin) ''
        patchelf --set-rpath "${
          lib.makeLibraryPath [
            pkgs.pcsclite
            pkgs.libxkbcommon
            pkgs.wayland
            pkgs.libGL
            pkgs.libx11
            pkgs.libxcursor
            pkgs.libxi
            pkgs.libxrandr
            pkgs.stdenv.cc.cc.lib
            pkgs.stdenv.cc.libc
          ]
        }" "$out/bin/rsk-emu"
        remove-references-to -t ${toolchain} "$out/bin/rsk-emu"
      '';
      RUSTFLAGS = lib.optionalString darwin "--remap-path-prefix=${toolchain}=/rust";
      disallowedReferences = [ toolchain ];
      buildPhase = ''
        cargo build --config .cargo/local-rs-key.toml --frozen --release \
          --target ${host} ${
            lib.optionalString (
              features != [ ]
            ) "--features ${lib.escapeShellArg (lib.concatStringsSep "," features)}"
          }
      '';
      installPhase = ''
        install -Dm755 target/${host}/release/rsk-emu $out/bin/rsk-emu
        cd ${picoem}/roms/rp2350
        echo "$(cat bootrom-combined.bin.sha256)  bootrom-combined.bin" | sha256sum -c
        install -Dm644 bootrom-combined.bin "$out/share/bootrom.bin"
        install -Dm644 LICENSE.TXT "$out/share/licenses/bootrom.txt"
        cp ${picoem}/LICENSE-* ${emulatorSource}/LICENSE "$out/share/licenses/"
        cat ${emulatorSource}/NOTICE ${picoem}/NOTICE > "$out/share/licenses/NOTICE"
      '';
    };
  device = mkDevice [ ];
  guest = import ./compat-guest.nix {
    inherit
      pkgs
      nixpkgs
      ccidOverlay
      ;
  };
  # Changing the USB fixtures should leave the firmware build intact.
  testFirmware =
    drv:
    drv.overrideAttrs {
      src = lib.fileset.toSource {
        root = ../.;
        fileset = lib.fileset.unions [
          ../.cargo
          ../Cargo.toml
          ../Cargo.lock
          ../crates
          ../firmware
          ../scripts/build
          ../rsk-wipe
          ../scripts/build.sh
          ../third_party
        ];
      };
    };
  elf = testFirmware firmware.packages.firmware;
  fw = builtins.fromTOML (builtins.readFile ../firmware/Cargo.toml);
  supported = builtins.attrNames (builtins.intersectAttrs fw.features emu.features);
  build =
    {
      backend,
      board,
      features,
    }:
    assert lib.all (f: lib.elem f supported) features;
    if backend == "native" then
      mkDevice features
    else
      testFirmware (
        firmware.lib.mkFirmware (
          {
            name = "test-firmware";
            features = lib.concatStringsSep "," (features ++ lib.optional (board != "default") "display");
          }
          // lib.optionalAttrs (board != "default") (firmware.lib.displayBoard (lib.hasSuffix "-v2" board))
        )
      );
  arch = pkgs.stdenv.hostPlatform.qemuArch;
  source = builtins.unsafeDiscardStringContext (
    builtins.hashString "sha256" (toString device.drvPath + toString elf.drvPath)
  );
  resources = pkgs.writeText "rs-key-test-vm.json" (
    builtins.toJSON {
      inherit arch guest;
      image = "${elf}/firmware.elf";
      displayImage = "${testFirmware firmware.packages.firmware-display}/firmware-display.elf";
      rom = "${device}/share/bootrom.bin";
      nc = "${pkgs.netcat}/bin/nc";
      qemu = "${pkgs.qemu_kvm}/bin/qemu-system-${arch}";
    }
  );
  launcher = {
    inherit version;
    meta.mainProgram = "rsk-emu";
  };
  emulator = pkgs.runCommand "rsk-emu" launcher (
    ''
      mkdir -p "$out/bin"
      ln -s ${device}/bin/rsk-emu "$out/bin/rsk-emu"
    ''
    + (
      if darwin then
        ''
          app="$out/Applications/RS-Key Emulator.app/Contents"
          mkdir -p "$app/MacOS"
          ln -s "${device}/bin/rsk-emu" "$app/MacOS/rsk-emu"
          cat > "$app/Info.plist" <<'EOF'
          <?xml version="1.0" encoding="UTF-8"?>
          <plist version="1.0"><dict>
            <key>CFBundleExecutable</key><string>rsk-emu</string>
            <key>CFBundleName</key><string>RS-Key Emulator</string>
            <key>CFBundleIdentifier</key><string>org.rs-key.emulator</string>
            <key>CFBundleShortVersionString</key><string>${version}</string>
            <key>CFBundlePackageType</key><string>APPL</string>
            <key>NSHighResolutionCapable</key><true/>
          </dict></plist>
          EOF
        ''
      else
        ''
          mkdir -p "$out/share/applications"
          install -Dm644 ${emulatorSource}/packaging/rsk-emu.svg "$out/share/icons/hicolor/scalable/apps/rsk-emu.svg"
          install -Dm644 ${emulatorSource}/packaging/rsk-emu.bash "$out/share/bash-completion/completions/rsk-emu"
          substitute ${emulatorSource}/packaging/rsk-emu.desktop "$out/share/applications/rsk-emu.desktop" \
            --replace-fail 'Exec=rsk-emu' 'Exec=${device}/bin/rsk-emu'
        ''
    )
  );

in
{
  inherit
    device
    emulator
    resources
    guest
    build
    source
    ;
  imageElf = elf;
}
