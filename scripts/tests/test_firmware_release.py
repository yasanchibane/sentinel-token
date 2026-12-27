# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors

"""Exercise the unsigned release gate without network, credentials or hardware."""

from pathlib import Path
import json
import subprocess
import sys

import pytest

sys.path.insert(0, str(Path(__file__).resolve().parents[1]))
import release
sys.path.pop(0)

REVISION = "a" * 40
VERSION = "0.0.0"


@pytest.fixture
def artifacts(tmp_path):
    root = tmp_path / "inputs"
    root.mkdir()
    for name in release.expected(VERSION):
        (root / name).write_bytes(b"test")
    for suffix, name in (("", "firmware"), ("-nonsecure", "firmware-ns")):
        (root / f"rs-key-v{VERSION}-sbom{suffix}.cdx.json").write_text(json.dumps({
            "bomFormat": "CycloneDX", "metadata": {"component": {"name": name}}}))
    release.record(root, VERSION, REVISION)
    return root


def test_assembly_never_publishes_or_overwrites(artifacts, tmp_path):
    out = tmp_path / "dist"
    release.assemble([artifacts], out, VERSION, REVISION)
    assert len((out / "SHA256SUMS").read_text().splitlines()) == len(release.expected(VERSION))
    assert not list(out.glob("*sigstore*"))
    with pytest.raises(FileExistsError):
        release.assemble([artifacts], out, VERSION, REVISION)
    with pytest.raises(ValueError, match="duplicate"):
        release.index([artifacts, artifacts], VERSION, REVISION)
    with pytest.raises(ValueError, match="unexpected or missing"):
        release.index([artifacts], "0.0.1", REVISION)
    with pytest.raises(ValueError, match="revision in build record"):
        release.index([artifacts], VERSION, "b" * 40)
    assert not (out / release.RECORD).exists()
    (artifacts / release.RECORD).unlink()
    with pytest.raises(ValueError, match="missing build record"):
        release.assemble([artifacts], tmp_path / "second", VERSION, REVISION)


@pytest.mark.parametrize("what", ["missing", "hash", "sbom"])
def test_bad_firmware_inputs_are_refused(artifacts, tmp_path, what):
    image = next(artifacts.glob("*.uf2"))
    if what == "missing":
        image.unlink()
    elif what == "hash":
        image.write_bytes(b"other")
    else:
        sbom = next(artifacts.glob("*.cdx.json"))
        sbom.write_text("{}")
        record = artifacts / release.RECORD
        data = json.loads(record.read_text())
        data["sha256"][sbom.name] = release.digest(sbom)
        record.write_text(json.dumps(data))
    with pytest.raises(ValueError):
        release.assemble([artifacts], tmp_path / "dist", VERSION, REVISION)
    assert not (tmp_path / "dist").exists()


def test_verification_pins_the_tag_repository_and_workflow(artifacts, tmp_path, monkeypatch):
    folder = tmp_path / "dist"
    release.assemble([artifacts], folder, VERSION, REVISION)
    file = next(folder.glob("*.uf2"))
    with pytest.raises(ValueError, match="missing release evidence"):
        release.verify_download(file, VERSION, REVISION)
    for name in ("SHA256SUMS.sigstore.json", "rs-key-v0.0.0.intoto.jsonl"):
        (folder / name).write_bytes(b"fixture")
    calls = []

    def command(args, *, check):
        assert check
        calls.append(args)

    monkeypatch.setattr(subprocess, "run", command)
    release.verify_download(file, VERSION, REVISION)
    cosign, gh = calls
    assert "https://github.com/TheMaxMur/RS-Key/.github/workflows/release-build.yml@refs/tags/v0.0.0" in cosign
    for args in calls:
        assert "TheMaxMur/RS-Key" in args and "refs/tags/v0.0.0" in args
    assert gh[gh.index("--source-digest") + 1] == REVISION
    assert gh[gh.index("--signer-workflow") + 1] == release.WORKFLOW
    file.write_bytes(b"changed")
    with pytest.raises(ValueError, match="signed checksums"):
        release.verify_download(file, VERSION, REVISION)
    assert len(calls) == 3


def test_release_requires_provenance_for_all_firmware(artifacts, tmp_path, monkeypatch):
    folder = tmp_path / "dist"
    release.assemble([artifacts], folder, VERSION, REVISION)
    with pytest.raises(ValueError, match="incomplete"):
        release.verify_set(folder, VERSION, REVISION)
    for name in ("SHA256SUMS.sigstore.json", "rs-key-v0.0.0.intoto.jsonl"):
        (folder / name).write_bytes(b"fixture")
    subjects = []

    def command(args, *, check):
        assert check
        if args[0] == "gh":
            subjects.append(args[3].name)

    monkeypatch.setattr(subprocess, "run", command)
    release.verify_set(folder, VERSION, REVISION)
    assert sorted(subjects) == sorted(release.expected(VERSION))
    assert len(subjects) == 18
    with pytest.raises(ValueError, match="version"):
        release.verify_download(next(folder.glob("*.uf2")), "0.0.1", REVISION)
    sums = folder / "SHA256SUMS"
    sums.write_bytes(sums.read_bytes() * 2)
    with pytest.raises(ValueError, match="duplicate"):
        release.verify_set(folder, VERSION, REVISION)


@pytest.mark.parametrize("change", ["sums", "package", "extra", "revision", "digest"])
def test_signer_accepts_only_the_checked_job_output(artifacts, tmp_path, change):
    folder = tmp_path / "dist"
    release.assemble([artifacts], folder, VERSION, REVISION)
    sums = folder / "SHA256SUMS"
    expected = release.digest(sums)
    release.check_candidate(folder, VERSION, REVISION, expected)
    revision = REVISION
    if change == "sums":
        sums.write_bytes(sums.read_bytes()[1:])
    elif change == "package":
        next(folder.glob("*.uf2")).write_bytes(b"other")
    elif change == "extra":
        (folder / "arch.sig").touch()
    elif change == "revision":
        revision = "f" * 40
    else:
        expected = "c" * 64
    with pytest.raises(ValueError):
        release.check_candidate(folder, VERSION, revision, expected)


@pytest.mark.parametrize("reason", ["wrong signer", "wrong repository", "wrong tag", "wrong revision"])
def test_failed_signature_or_provenance_stops_verification(artifacts, tmp_path, monkeypatch, reason):
    folder = tmp_path / "dist"
    release.assemble([artifacts], folder, VERSION, REVISION)
    for name in ("SHA256SUMS.sigstore.json", "rs-key-v0.0.0.intoto.jsonl"):
        (folder / name).write_bytes(b"fixture")
    flags = {
        "wrong signer": ("cosign", "--certificate-identity"),
        "wrong repository": ("cosign", "--certificate-github-workflow-repository"),
        "wrong tag": ("gh", "--source-ref"),
        "wrong revision": ("gh", "--source-digest"),
    }
    tool, flag = flags[reason]

    def reject(args, *, check):
        if args[0] == tool and flag in args and check:
            raise subprocess.CalledProcessError(1, args)

    monkeypatch.setattr(subprocess, "run", reject)
    with pytest.raises(subprocess.CalledProcessError) as error:
        release.verify_set(folder, VERSION, REVISION)
    assert error.value.cmd[0] == tool
