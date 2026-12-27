# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors

"""Check candidate inputs and assemble the unsigned release in a new directory."""

import argparse
import json
from pathlib import Path
import re
import shutil
import subprocess
import tempfile

import hashlib

VERSION = r"(?:0|[1-9][0-9]*)(?:\.(?:0|[1-9][0-9]*)){2}"


def digest(path):
    with path.open("rb") as file:
        return hashlib.file_digest(file, "sha256").hexdigest()


ROOT = Path(__file__).resolve().parents[1]
REPO = "TheMaxMur/RS-Key"
WORKFLOW = f"{REPO}/.github/workflows/release-build.yml"
RECORD = "build-record.json"


def firmware_packages():
    workflow = (ROOT / ".github/workflows/release-build.yml").read_text(encoding="utf-8")
    runs = re.findall(r"^\s*for pkg in (firmware [\w -]+); do$", workflow, re.M)
    if len(runs) != 2 or runs[0] != runs[1]:
        raise ValueError("firmware build and reproducibility lists must agree")
    packages = runs[0].split()
    if len(set(packages)) != len(packages) or any("no-touch" in p for p in packages):
        raise ValueError("invalid firmware flavors")
    return packages


def firmware(version):
    return {package: f"rs-key-v{version}-{package.removeprefix('firmware').lstrip('-') or 'default'}.uf2"
            for package in firmware_packages()}


def build_firmware(dest, version, revision):
    expected(version)
    if subprocess.check_output(["git", "rev-parse", "HEAD"], text=True).strip() != revision:
        raise ValueError("wrong firmware revision")
    dest.mkdir()
    for package, filename in firmware(version).items():
        build = ["nix", "build", "--no-link", f".#{package}"]
        path = Path(subprocess.check_output([*build, "--print-out-paths"], text=True).strip())
        subprocess.run([*build, "--rebuild"], check=True)
        shutil.copyfile(path / f"{package}.uf2", dest / filename)
    for suffix, folder, name in (("", ROOT / "firmware", "firmware"),
                                 ("-nonsecure", ROOT / "firmware/trustzone/nonsecure", "firmware-ns")):
        subprocess.run(["nix", "develop", "-c", "cargo", "cyclonedx", "--manifest-path",
                        folder / "Cargo.toml", "--target", "thumbv8m.main-none-eabihf",
                        "--format", "json"], check=True)
        shutil.copyfile(folder / f"{name}.cdx.json", dest / f"rs-key-v{version}-sbom{suffix}.cdx.json")
    record(dest, version, revision)


def expected(version):
    if not re.fullmatch(VERSION, version):
        raise ValueError("use a numeric X.Y.Z version")
    files = set(firmware(version).values()) | {f"rs-key-v{version}-sbom{suffix}.cdx.json"
                                for suffix in ("", "-nonsecure")}
    return files


def notes(version):
    change = (ROOT / "CHANGELOG.md").read_text(encoding="utf-8")
    section = "Unreleased" if version == "0.0.0" else version
    match = re.search(r"^## \[" + re.escape(section) + r"\][^\n]*\n(.*?)(?=^## \[|\Z)",
                      change, re.M | re.S)
    if not match or not match[1].strip():
        raise ValueError("candidate version missing from CHANGELOG")
    if section != "Unreleased":
        headings = re.split(r"^### ([^\n]+)\n", match[1], flags=re.M)
        parts = [heading.strip() for heading, body in zip(headings[1::2], headings[2::2]) if body.strip()]
        if parts.count("Firmware") != 1:
            raise ValueError("include Firmware release notes")
    return match[1].strip() + "\n"


def check_sbom_paths(document):
    if "file:///" in document:
        raise ValueError("firmware SBOM contains an absolute file URI")


def record(folder, version, revision):
    """Keep the producing job's inventory separate from final release evidence."""
    allowed = expected(version)
    if not re.fullmatch("[0-9a-f]{40}", revision):
        raise ValueError("full source commit required")
    hashes = {}
    for path in folder.iterdir():
        if path.name not in allowed or path.is_symlink() or not path.is_file() or not path.stat().st_size:
            raise ValueError(f"invalid build output {path.name}")
        if path.name.endswith(".cdx.json"):
            bom = json.loads(path.read_bytes())
            component = bom.get("metadata", {}).get("component")
            if not isinstance(component, dict):
                raise ValueError("firmware SBOM mismatch")
            props = component.setdefault("properties", [])
            if any(row["name"] == "rs-key:revision" for row in props):
                raise ValueError("duplicate revision in input SBOM")
            props.append({"name": "rs-key:revision", "value": revision})
            # Cargo uses the same path ID in bom-ref, ref and dependsOn.
            # Replace only the checkout prefix and keep every graph edge.
            document = json.dumps(bom, sort_keys=True).replace(
                f'"path+{ROOT.as_uri()}/', '"workspace:')
            check_sbom_paths(document)
            path.write_text(document + "\n", encoding="utf-8")
        hashes[path.name] = digest(path)
    if not hashes:
        raise ValueError("empty build")
    with (folder / RECORD).open("x", encoding="utf-8") as file:
        json.dump({"version": version, "revision": revision, "sha256": hashes}, file, sort_keys=True)


def index(directories, version, revision):
    files = {}
    for folder in directories:
        record_path = folder / RECORD
        if record_path.is_symlink() or not record_path.is_file():
            raise ValueError("missing build record")
        data = json.loads(record_path.read_bytes())
        hashes = data.get("sha256")
        if (data.get("version") != version or data.get("revision") != revision or
                not isinstance(hashes, dict) or not hashes or
                set(hashes) != {p.name for p in folder.iterdir()} - {RECORD}):
            raise ValueError("unexpected or missing files or revision in build record")
        for path in folder.iterdir():
            if path.name == RECORD:
                continue
            if path.name in files:
                raise ValueError(f"duplicate {path.name}")
            if path.is_symlink() or not path.is_file() or path.stat().st_size == 0:
                raise ValueError(f"invalid asset {path.name}")
            files[path.name] = (path, hashes[path.name])
    difference = expected(version) ^ files.keys()
    if difference:
        raise ValueError(f"unexpected or missing attachments: {sorted(difference)}")
    return files


def inputs(files, version, revision):
    if not re.fullmatch("[0-9a-f]{40}", revision):
        raise ValueError("full source commit required")
    for suffix, name in (("", "firmware"), ("-nonsecure", "firmware-ns")):
        bom = json.loads(files[f"rs-key-v{version}-sbom{suffix}.cdx.json"].read_bytes())
        check_sbom_paths(json.dumps(bom))
        component = bom.get("metadata", {}).get("component", {})
        commits = [p["value"] for p in component.get("properties", []) if p["name"] == "rs-key:revision"]
        if bom.get("bomFormat") != "CycloneDX" or component.get("name") != name or commits != [revision]:
            raise ValueError("firmware SBOM mismatch")


def assemble(directories, dest, version, revision):
    if dest.exists():
        raise FileExistsError("choose a new destination")
    sources = index(directories, version, revision)
    body = notes(version)
    dest.parent.mkdir(parents=True, exist_ok=True)
    with tempfile.TemporaryDirectory(dir=dest.parent) as tmp:
        stage = Path(tmp)
        files = {}
        lines = []
        for name, (path, checksum) in sorted(sources.items()):
            files[name] = shutil.copyfile(path, stage / name)
            if digest(files[name]) != checksum:
                raise ValueError(f"{name} differs from build record")
            lines.append(f"{checksum}  ./{name}\n")
        inputs(files, version, revision)
        (stage / "SHA256SUMS").write_text("".join(lines), encoding="ascii", newline="\n")
        stage.rename(dest)
    return body


def verify_checksums(folder, version, revision):
    names = expected(version)
    if not re.fullmatch("[0-9a-f]{40}", revision):
        raise ValueError("full source commit required")
    sums = folder / "SHA256SUMS"
    bundle = folder / "SHA256SUMS.sigstore.json"
    provenance = folder / f"rs-key-v{version}.intoto.jsonl"
    for path in (sums, bundle, provenance):
        if not path.is_file() or path.is_symlink() or path.stat().st_size == 0:
            raise ValueError(f"missing release evidence {path.name}")
    ref = f"refs/tags/v{version}"
    subprocess.run(["cosign", "verify-blob", "--bundle", bundle, "--certificate-identity",
                    f"https://github.com/{WORKFLOW}@{ref}", "--certificate-oidc-issuer",
                    "https://token.actions.githubusercontent.com", "--certificate-github-workflow-ref",
                    ref, "--certificate-github-workflow-repository", REPO, sums], check=True)
    return read_checksums(sums, names)


def check_candidate(folder, version, revision, expected_digest):
    """The verifier sends its digest via a job output, independently of the files."""
    names = expected(version)
    sums = folder / "SHA256SUMS"
    if ({p.name for p in folder.iterdir()} != names | {sums.name} or
            any(p.is_symlink() or not p.is_file() or not p.stat().st_size for p in folder.iterdir()) or
            digest(sums) != expected_digest):
        raise ValueError("unexpected files or changed checksum manifest")
    listed = read_checksums(sums, names)
    files = {name: folder / name for name in names}
    if any(digest(path) != listed[name] for name, path in files.items()):
        raise ValueError("changed build output")
    inputs(files, version, revision)


def read_checksums(sums, names):
    listed = {}
    for line in sums.read_text(encoding="utf-8").splitlines():
        match = re.fullmatch(r"([0-9a-f]{64})  (?:\./)?([^/\\]+)", line)
        if not match or match[2] in listed:
            raise ValueError("invalid or duplicate checksum")
        listed[match[2]] = match[1]
    if listed.keys() != names:
        raise ValueError("unexpected signed inventory")
    return listed


def verify_asset(asset, version, revision, listed):
    if (asset.is_symlink() or not asset.is_file() or listed[asset.name] != digest(asset)):
        raise ValueError("asset or release inventory differs from signed checksums")
    ref = f"refs/tags/v{version}"
    provenance = asset.parent / f"rs-key-v{version}.intoto.jsonl"
    subprocess.run(["gh", "attestation", "verify", asset, "--bundle", provenance, "--repo", REPO,
                    "--signer-workflow", WORKFLOW, "--source-ref", ref,
                    "--source-digest", revision], check=True)


def verify_download(asset, version, revision):
    """Check the file against the signed inventory and its source attestation."""
    if asset.name not in expected(version) or asset.is_symlink() or not asset.is_file():
        raise ValueError("asset does not belong to this version")
    verify_asset(asset, version, revision, verify_checksums(asset.parent, version, revision))


def verify_set(folder, version, revision):
    files = expected(version)
    evidence = {"SHA256SUMS", "SHA256SUMS.sigstore.json", f"rs-key-v{version}.intoto.jsonl"}
    if {p.name for p in folder.iterdir()} != files | evidence:
        raise ValueError("unexpected or incomplete release directory")
    for name in evidence:
        path = folder / name
        if path.is_symlink() or not path.is_file() or not path.stat().st_size:
            raise ValueError(f"invalid release evidence {name}")
    listed = verify_checksums(folder, version, revision)
    for name in sorted(files):
        verify_asset(folder / name, version, revision, listed)
    inputs({name: folder / name for name in files}, version, revision)


if __name__ == "__main__":
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--version", required=True)
    parser.add_argument("--revision", required=True)
    sub = parser.add_subparsers(dest="action", required=True)
    images = sub.add_parser("firmware")
    images.add_argument("--out", type=Path, required=True)
    built = sub.add_parser("record")
    built.add_argument("folder", type=Path)
    prepare = sub.add_parser("assemble")
    prepare.add_argument("--out", type=Path, required=True)
    prepare.add_argument("inputs", type=Path, nargs="+")
    check = sub.add_parser("verify-download")
    check.add_argument("asset", type=Path)
    candidate = sub.add_parser("check-candidate")
    candidate.add_argument("folder", type=Path)
    candidate.add_argument("digest")
    check_set = sub.add_parser("verify-set", help="check the signed inventory and every attestation")
    check_set.add_argument("folder", type=Path)
    args = parser.parse_args()
    if args.action == "assemble":
        text = assemble(args.inputs, args.out, args.version, args.revision)
        print(f"Unsigned release candidate. {len(expected(args.version))} files.\n\n{text}")
    elif args.action == "firmware":
        build_firmware(args.out, args.version, args.revision)
    elif args.action == "record":
        record(args.folder, args.version, args.revision)
    elif args.action == "check-candidate":
        check_candidate(args.folder, args.version, args.revision, args.digest)
    elif args.action == "verify-set":
        verify_set(args.folder, args.version, args.revision)
    else:
        verify_download(args.asset, args.version, args.revision)
