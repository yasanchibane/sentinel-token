<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Supply chain

<span id="what-every-release-carries"></span>A [firmware release](releases.md#what-a-release-contains) includes
board images, CycloneDX dependency lists (SBOMs), a signed checksum
manifest and a copy of the build provenance.

For [rsk-emu](https://github.com/RS-Key/rsk-emu/releases), use the
[emulator package verifier](emulator/install/source.md#verify-a-release-package).
Each project signs its own manifest.

## Verifying a download

Download `SHA256SUMS` and `SHA256SUMS.sigstore.json` alongside your file.
Keep the original filenames. Replace `<tag>` throughout with the release
tag you expect, including the leading `v`.

**Check a firmware download.** With `rsk`, cosign and the GitHub CLI installed,
run the following check. It needs no board and writes nothing to one.

```sh
rsk flash --dry-run rs-key-<tag>-default.uf2
```

`rsk` reads the tag from `rs-key-<tag>-sbom.cdx.json` in the signed
manifest and runs the checks below. If `gh` is missing, it warns and
skips provenance. An outdated `gh` without `--source-ref`, a missing
signature, an ambiguous tag or a failed check stops verification.
Reserve `--local-build` for your own builds. It skips all release checks.

**Manual verification.** Run each step in the download directory. Stop if
any check fails.

<span id="2-checksum-signature-keyless-cosign"></span>

### 1. Checksum signature (keyless cosign)

The commands below use `RS-Key/RS-Key` for releases published by the
organization. Releases through `v0.5.0` were signed under `TheMaxMur/RS-Key`.
For an archived release, check the tag and commit against the original
release first. Use its original publisher in every repository and workflow
argument. Never retry a failed verification with a different owner.

```sh
cosign verify-blob \
  --bundle SHA256SUMS.sigstore.json \
  --certificate-identity-regexp '^https://github\.com/RS-Key/RS-Key/\.github/workflows/release-build\.yml@refs/tags/v.*$' \
  --certificate-github-workflow-ref refs/tags/<tag> \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  --certificate-github-workflow-repository RS-Key/RS-Key \
  SHA256SUMS
```

Cosign checks the signature and its entry in the public Rekor log.
Other repositories can call the same workflow, so check the calling
repository and tag as well as the signer. Through v0.4.11, a manual run
could build a different tag from the one that started it. Through v0.4.10
the bundle was called `SHA256SUMS.cosign.bundle`. Use that filename with
`--bundle` for those releases.

### 2. File checksums

For a single file, run `sha256sum` and compare the entire digest with the
entry for that exact filename in the verified manifest.

```sh
sha256sum rs-key-<tag>-default.uf2
```

If you downloaded every file listed in the manifest, check them together.

```sh
sha256sum -c SHA256SUMS
```

### 3. Build provenance (GitHub attestation)

```sh
gh attestation verify rs-key-<tag>-default.uf2 \
  --repo RS-Key/RS-Key \
  --signer-workflow RS-Key/RS-Key/.github/workflows/release-build.yml \
  --source-ref refs/tags/<tag>
```

Substitute the filename of each image you want to check.
The attestation identifies the signing workflow and source tag.

<span id="1-reproducible-build"></span>

## Reproducing the build

On Linux, build the same flavor from the tagged checkout with its locked
inputs. Compare the digest with the matching entry in `SHA256SUMS`.

```sh
git checkout <tag>
nix build .#firmware
sha256sum result/firmware.uf2
```

CI rebuilds each firmware image and rejects any byte difference.
Matching builds alone cannot establish that the compiler preserved
the source's safety properties.

Release images ship unencrypted and without a secure-boot seal. For
secure boot, [seal a verified image with your own key](production.md).

<span id="dependency-review--cargo-vet"></span>

## Dependency review

`nix develop -c cargo vet --locked` requires an audit or an explicit
[exemption](https://github.com/RS-Key/RS-Key/tree/main/supply-chain)
for each covered dependency. An exemption records a gap in review.
The separate TUI workspace uses `cargo-deny` and Dependabot.

See the [toolchain inventory](build-evidence.md#the-toolchain-that-builds-it)
and [release commands](build-evidence.md#the-release-procedure-command-by-command)
for the pinned inputs, checks and their limits.
