<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Supply chain

Each [release](releases.md#what-a-release-contains) includes 16 firmware
images, desktop packages, CycloneDX dependency lists (SBOMs), a signed
checksum manifest and a copy of the build provenance.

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

**Check a desktop package.** Follow [Check one desktop package](releases.md#check-one-desktop-package)
to verify the file against the expected commit using the release copy of
the provenance, `rs-key-<tag>.intoto.jsonl`.

**Manual verification.** Run each step in the download directory. Stop if
any check fails.

### 1. Checksum signature (keyless cosign)

```sh
cosign verify-blob \
  --bundle SHA256SUMS.sigstore.json \
  --certificate-identity-regexp '^https://github\.com/TheMaxMur/RS-Key/\.github/workflows/release-build\.yml@refs/tags/v.*$' \
  --certificate-github-workflow-ref refs/tags/<tag> \
  --certificate-oidc-issuer https://token.actions.githubusercontent.com \
  --certificate-github-workflow-repository TheMaxMur/RS-Key \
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
  --repo TheMaxMur/RS-Key \
  --signer-workflow TheMaxMur/RS-Key/.github/workflows/release-build.yml \
  --source-ref refs/tags/<tag>
```

Substitute each filename you want to check. The attestation identifies
the signing workflow and source tag. The signing runner cannot establish
how each platform compiled and packaged its executables.

## Reproducing the build

On Linux, build the same flavor from the tagged checkout with its locked
inputs. Compare the digest with the matching entry in `SHA256SUMS`.

```sh
git checkout <tag>
nix build .#firmware
sha256sum result/firmware.uf2
```

CI rebuilds each firmware image and rejects any byte difference. For DMG
and MSI packages, compare the installed executables because installer
metadata can vary. A matching build says nothing about whether the
compiler preserved the source's safety properties.

Release images ship unencrypted and without a secure-boot seal. For
secure boot, [seal a verified image with your own key](production.md).

## Dependency review

`nix develop -c cargo vet --locked` requires an audit or an explicit
[exemption](https://github.com/TheMaxMur/RS-Key/tree/main/supply-chain)
for each covered dependency. An exemption records a gap in review.
The separate TUI workspace uses `cargo-deny` and Dependabot.

See the [toolchain inventory](build-evidence.md#the-toolchain-that-builds-it)
and [release commands](build-evidence.md#the-release-procedure-command-by-command)
for the pinned inputs, checks and their limits.
