# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors

"""The firmware suite must exercise this checkout, including uncommitted changes."""

import importlib.util
import json
from pathlib import Path
import tomllib

import pytest

MODULE = Path(__file__).resolve().parents[1] / "emu-cargo.py"


@pytest.fixture
def runner(tmp_path, monkeypatch):
    monkeypatch.delenv("GITHUB_ACTIONS", raising=False)
    monkeypatch.syspath_prepend(str(MODULE.parent))
    spec = importlib.util.spec_from_file_location("emu_cargo", MODULE)
    module = importlib.util.module_from_spec(spec)
    spec.loader.exec_module(module)
    base = tmp_path / "\u041f\u0440\u043e\u0435\u043a\u0442 1"
    app = tmp_path / "host"
    base.mkdir()
    (app / ".cargo").mkdir(parents=True)
    target = base / "target/emu"
    monkeypatch.setattr(module, "ROOT", base)
    monkeypatch.setattr(module, "APP", app)
    monkeypatch.setattr(module, "TARGET", target)
    monkeypatch.setattr(module, "LOCK", target / "Cargo.lock")
    monkeypatch.setattr(module, "CONFIG", target / "firmware.toml")
    for root in (app, base):
        (root / "Cargo.lock").write_text(
            '[[package]]\nsource="git+https://github.com/embassy-rs/embassy?branch=main#original"\n')
    (app / ".cargo/local-rs-key.toml").write_text(
        '[resolver]\nlockfile-path = "target/local/Cargo.lock"\n'
        '[env]\nRSK_EMU_CONFIG = { value = ".cargo/local-rs-key.toml", relative = true }\n'
        '[patch.crates-io]\np256 = { path = "../RS-Key/third_party/p256" }\n')
    module.configure()
    return module


def test_separate_lock_and_absolute_paths_from_another_directory(runner, tmp_path, monkeypatch):
    monkeypatch.chdir(tmp_path)
    config = tomllib.loads(runner.CONFIG.read_text(encoding="utf-8"))
    assert Path(config["resolver"]["lockfile-path"]) == runner.LOCK
    assert Path(config["env"]["RSK_EMU_CONFIG"]["value"]) == runner.CONFIG
    assert Path(config["patch"]["crates-io"]["p256"]["path"]) == runner.ROOT / "third_party/p256"
    pinned = runner.APP / "Cargo.lock"
    assert pinned.read_bytes() == runner.LOCK.read_bytes()
    runner.LOCK.write_text("local")
    runner.configure()
    assert runner.LOCK.read_text() == "local"
    assert pinned.read_bytes() == (runner.ROOT / "Cargo.lock").read_bytes()


def graph(runner):
    return {"packages": [
        {"name": name, "manifest_path": str(runner.ROOT / folder / name / "Cargo.toml"), "source": None}
        for folder, names in (("crates", ("rsk-device", "rsk-ui", "rsk-usb", "rsk-phy")),
                              ("third_party", runner.FORKS)) for name in names
    ]}


@pytest.mark.parametrize("name", ["p256", "rsk-phy"])
@pytest.mark.parametrize("source", ["git+https://example.invalid", None])
def test_one_foreign_package_fails_before_build(runner, name, source):
    data = graph(runner)
    runner.verify(data)
    row = next(p for p in data["packages"] if p["name"] == name)
    row["source"] = source
    if source is None:
        row["manifest_path"] = str(runner.APP / name / "Cargo.toml")
    with pytest.raises(SystemExit, match=f"{name} must come from"):
        runner.verify(data)


def test_missing_package_and_drifted_embassy_are_refused(runner):
    data = graph(runner)
    data["packages"].pop()
    with pytest.raises(SystemExit, match="incomplete firmware graph"):
        runner.verify(data)
    runner.LOCK.write_text(runner.LOCK.read_text().replace("original", "other"))
    with pytest.raises(SystemExit, match="Embassy revisions differ"):
        runner.verify(graph(runner))


def test_clippy_receives_firmware_config_after_the_subcommand(runner, monkeypatch, capsys):
    monkeypatch.setenv("CI", "true")
    monkeypatch.setenv("GITHUB_SHA", "a" * 40)
    monkeypatch.setenv("RSK_EMU_REVISION", "b" * 40)

    def output(args, **kwargs):
        if args[0] == "rustc":
            return "aarch64-apple-darwin"
        assert "metadata" in args
        return json.dumps(graph(runner))

    calls = []
    monkeypatch.setattr(runner.subprocess, "check_output", output)
    monkeypatch.setattr(runner.subprocess, "call", lambda args, **kw: calls.append(args) or 0)
    assert runner.main(["clippy", "--locked", "--", "-D", "warnings"]) == 0
    log = capsys.readouterr().err
    assert "a" * 40 in log and "b" * 40 in log
    assert all(row["manifest_path"] in log for row in graph(runner)["packages"])
    assert calls == [["cargo", "clippy", "--config", str(runner.CONFIG),
                      "--locked", "--", "-D", "warnings"]]


def test_pinned_release_cannot_replace_pr_sources_at_the_command_boundary(runner, monkeypatch):
    packages = graph(runner)
    device = next(p for p in packages["packages"] if p["name"] == "rsk-device")
    device["source"] = "git+https://github.com/TheMaxMur/RS-Key#old"

    def output(args, **kwargs):
        if args[0] == "rustc":
            return "x86_64-pc-windows-msvc"
        assert args[:4] == ["cargo", "metadata", "--config", str(runner.CONFIG)]
        assert kwargs["cwd"] == runner.APP
        assert kwargs["env"]["CARGO_TARGET_DIR"] == str(runner.TARGET)
        return json.dumps(packages)

    monkeypatch.setattr(runner.subprocess, "check_output", output)
    monkeypatch.setattr(runner.subprocess, "call", lambda *a, **kw: pytest.fail("build started"))
    with pytest.raises(SystemExit, match="rsk-device must come from"):
        runner.main(["check", "--locked", "--tests", "--target", "x86_64-pc-windows-msvc"])


def test_changed_runner_replaces_the_cached_seed(runner):
    pinned = runner.APP / "Cargo.lock"
    runner.LOCK.write_text("stale")
    pinned.write_text(pinned.read_text().replace("original", "updated"))
    runner.configure()
    assert runner.LOCK.read_bytes() == pinned.read_bytes()


def test_ci_does_not_pick_an_unrequested_sibling(runner, monkeypatch):
    (runner.ROOT.parent / "rsk-emu").mkdir()
    monkeypatch.setenv("CI", "true")
    monkeypatch.delenv("RSK_EMU_PIN", raising=False)
    monkeypatch.delenv("RSK_EMU_SOURCE", raising=False)
    with pytest.raises(SystemExit, match="use nix develop"):
        runner.emu_source.checkout(runner.ROOT)


def test_ci_checks_the_selected_checkout_before_cargo(runner, monkeypatch):
    monkeypatch.setenv("GITHUB_ACTIONS", "true")
    monkeypatch.setenv("RSK_EMU_PIN", str(runner.ROOT / "pin"))
    monkeypatch.setenv("RSK_EMU_REVISION", "a" * 40)
    pin = dict(type="github", owner="RS-Key", repo="rsk-emu", rev="a" * 40)
    nodes = {"root": {"inputs": {"rsk-emu": "app"}}, "app": {"locked": pin}}
    lock = runner.ROOT / "flake.lock"
    lock.write_text(json.dumps(dict(root="root", nodes=nodes)))
    monkeypatch.setattr(runner.subprocess, "check_output", lambda *a, **kw: "b" * 40)
    with pytest.raises(SystemExit, match="checkout differs"):
        runner.main(["build"])
    monkeypatch.setenv("RSK_EMU_REVISION", "b" * 40)
    with pytest.raises(SystemExit, match="revision differs"):
        runner.main(["build"])
    pin["owner"] = "other"
    lock.write_text(json.dumps(dict(root="root", nodes=nodes)))
    with pytest.raises(SystemExit, match="unexpected emulator source"):
        runner.main(["build"])
