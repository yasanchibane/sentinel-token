# Releases & verification

For a board, [choose a firmware image](hardware.md#tested-boards) from
[RS-Key releases](https://github.com/RS-Key/RS-Key/releases) and
[verify the download](#verify-a-download) before flashing.
For a virtual key, [download rsk-emu](https://github.com/RS-Key/rsk-emu/releases)
and [check the emulator package](#check-one-desktop-package).

The [firmware release workflow](https://github.com/RS-Key/RS-Key/blob/main/.github/workflows/release.yml)
rebuilds each image and signs the checksum manifest for the `v*` tag.

> **Pin the tag you intended to download.** Manual builds from another
> ref stop before the build. Tags through v0.4.11 still use a workflow
> that could publish a different build under the old tag. Check the tag
> in both the [signature](#check-a-complete-download) and
> [provenance](supply-chain.md#3-build-provenance-github-attestation).

## What a release contains

- **Sixteen firmware images**: `rs-key-<tag>-<flavor>.uf2`. Release builds keep
  physical confirmation enabled. The `no-touch` test feature is excluded.
  For silent FIDO assertions, see [presence policy](guides/fido2.md#touch-and-silent-assertions).

  | flavor | flags | use |
  |---|---|---|
  | `default` | touch | the normal build; start here |
  | `pqc` | + advertise-pqc | advertises all three ML-DSA sets in getInfo (breaks old Firefox) |
  | `fips` | + fips-profile | the locked FIPS-style policy ([guides/fips.md](guides/fips.md)) |
  | `fips-pqc` | + both | |
  | `strong-pin` | + strong-pin | 6-code-point PIN floor + trivial-PIN block ([build.md](build.md), [threat-model.md](threat-model.md)) |
  | `strong-pin-pqc` | + both | |
  | `always-uv` | + always-uv | bakes CTAP 2.1 `alwaysUv` on: user verification (a PIN) for every operation, U2F disabled. Set a PIN after flashing ([build.md](build.md)) |
  | `always-uv-pqc` | + both | |
  | `strict-up` | + strict-up | **not spec-conformant:** a touch on *every* assertion, so a WebAuthn `allowCredentials` login asks for two touches ([build.md](build.md)). Pick it only if you want that stricter stance |
  | `strict-up-pqc` | + both | |
  | `display` | + display | [Waveshare RP2350-Touch-LCD-2.8 V1](guides/display.md). [Check the revision](hardware.md#trusted-display) before flashing. V2 needs its own build |
  | `2mb` | `FLASH_SIZE=2M KVMAIN=896K` | 2 MB boards (Seeed XIAO RP2350, Waveshare RP2350-Zero-CM) |
  | `16mb` | `FLASH_SIZE=16M` | 16 MB boards (e.g. TenStar RP2350-USB) |
  | `romu` | `BOARD=romu` | Bitmerse Romu's 2 MiB flash, discrete RGB and capacitive touch |
  | `token2-pico` | `BOARD=token2-pico` + `pinplus` | Token2 Pico with 16 MiB flash, GPIO25 LED, BOOTSEL and the RS-Key AAGUID. `strict-up` and `advertise-pqc` are off. |
  | `strict-config` | + strict-config | the historical strict admin-write posture: config writes stay presence/PIN-gated and the ungated transport writes are refused ([build.md](build.md), [threat-model.md](threat-model.md)). The `default` build is now the permissive full-ykman admin surface |

  All sixteen present the default **RS-Key** USB identity: `0x1209:0xF1D2`
  (builds before `0x0A8A` use the test PID `0x1209:0x0001`). For the
  YubiKey-interop identity, build `VIDPID=Yubikey5` yourself ([build.md](build.md)).
- **`SHA256SUMS`** covers every UF2 and both firmware SBOMs.
- **`SHA256SUMS.sigstore.json`** contains the keyless
  [cosign](https://docs.sigstore.dev/) signature of `SHA256SUMS`.
  Sigstore/Fulcio uses the GitHub OIDC identity of the reusable workflow
  `release-build.yml`. Rekor logs the signature. Immutable releases through
  v0.4.10 use the name `SHA256SUMS.cosign.bundle`. Only the extension
  changed to `.sigstore.json`. The bytes and media type
  (`application/vnd.dev.sigstore.bundle.v0.3+json`) are identical.
- **`rs-key-<tag>.intoto.jsonl`** is an offline copy of the build
  provenance. GitHub's attestation API and Rekor hold the authoritative copy.
- **`rs-key-<tag>-sbom.cdx.json`** and **`rs-key-<tag>-sbom-nonsecure.cdx.json`**:
  CycloneDX bills of materials for the Secure and Non-secure dependency trees.

> **Release images are unsigned for secure boot.** Cosign identifies the
> builder. Before flashing a secure-boot device, seal the image with your
> own key using `nix run .#flash`. See [production.md](production.md).
> Only the unsigned payload is reproducible. A third party cannot
> reproduce your signer-specific seal.

## Verify a download

### Check a complete download

Download the files, `SHA256SUMS` and its signature. Use
`SHA256SUMS.sigstore.json` or, through v0.4.10, `SHA256SUMS.cosign.bundle`.
Substitute the downloaded filename and replace `<tag>` with the release tag.

The commands below use `RS-Key/RS-Key` for releases published by the
organization. Releases through `v0.5.0` were signed under `TheMaxMur/RS-Key`.
For an archived release, check the tag and commit against the original
release first. Use its original publisher in every repository and workflow
argument. Never retry a failed verification with a different owner.

```sh
# 1. the checksums file is authentic (keyless cosign — needs cosign >= 2.0)
#    The signer is the *reusable* build workflow (release-build.yml), not the
#    thin release.yml caller: a workflow_call job's OIDC identity is its own
#    job_workflow_ref, so that is what the Fulcio cert's SAN carries. The ref
#    flag pins the release's own tag; any repository can call the workflow, so
#    the last flag pins the repository of the run.
cosign verify-blob \
  --bundle SHA256SUMS.sigstore.json \
  --certificate-identity-regexp '^https://github\.com/RS-Key/RS-Key/\.github/workflows/release-build\.yml@refs/tags/v.*$' \
  --certificate-github-workflow-ref refs/tags/<tag> \
  --certificate-oidc-issuer 'https://token.actions.githubusercontent.com' \
  --certificate-github-workflow-repository RS-Key/RS-Key \
  SHA256SUMS

# 2. check every file in a complete download
sha256sum -c SHA256SUMS
```

Both checks must pass. The first authenticates `SHA256SUMS` against the
repository's release workflow. The second matches each file to the manifest.

### Check one desktop package

Choose the package for [Linux](emulator/install/linux.md),
[macOS](emulator/install/macos.md) or [Windows](emulator/install/windows.md).
Use the [emulator verifier](emulator/install/source.md#verify-a-release-package)
with the tag, commit and signed manifest from
[rsk-emu releases](https://github.com/RS-Key/rsk-emu/releases).
The platform SBOM identifies the firmware revision inside the app.

### Check and flash a firmware image

`rsk flash` checks the manifest signature and image digest before writing.
Keep `SHA256SUMS` and `SHA256SUMS.sigstore.json` next to the release UF2.
Put the board in BOOTSEL mode and run the command below.

```sh
rsk flash rs-key-<tag>-default.uf2    # --dry-run checks and writes nothing
```

It also runs `gh attestation verify`, pinned to the release's own tag, when the
GitHub CLI is installed, and says so when it is not
([supply-chain.md](supply-chain.md#3-build-provenance-github-attestation), step 3).

## Verify the build is reproducible

Rebuild with the same platform and `flake.lock` to compare the unsigned
firmware byte for byte.

```sh
git checkout <tag>
nix build .#firmware              # the default flavor (others: .#firmware-fips, …)
sha256sum result/firmware.uf2     # compare against SHA256SUMS for rs-key-<tag>-default.uf2
```

Linux produces the reference bytes published by CI. A matching digest
on Linux reproduces the release exactly. A macOS build may differ.
