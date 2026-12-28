#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors

"""Run the separate emulator against this firmware tree, including uncommitted edits."""

import hashlib
import json
import os
from pathlib import Path
import shutil
import subprocess
import sys
import tomllib

from checks import emu_source

ROOT = Path(__file__).resolve().parents[1]
APP = emu_source.checkout(ROOT)
TARGET = ROOT / "target/emu"
LOCK = TARGET / "Cargo.lock"
CONFIG = TARGET / "firmware.toml"
FORKS = {"crypto-bigint", "p256", "p384", "sequential-storage"}


def configure():
    template = APP / ".cargo/local-rs-key.toml"
    if not template.is_file():
        raise SystemExit("Set RSK_EMU_SOURCE to the rsk-emu checkout or place it beside RS-Key")
    TARGET.mkdir(exist_ok=True, parents=True)
    # Restoring a target cache must not select dependencies from an older runner.
    seed = APP / "Cargo.lock"
    stamp = TARGET / "seed.sha256"
    digest = hashlib.sha256(seed.read_bytes() + template.read_bytes()).hexdigest()
    if not LOCK.is_file() or not stamp.is_file() or stamp.read_text() != digest:
        shutil.copyfile(seed, LOCK)
        stamp.write_text(digest)
    text = template.read_text(encoding="utf-8")
    text = text.replace('"target/local/Cargo.lock"', json.dumps(LOCK.as_posix()))
    text = text.replace('".cargo/local-rs-key.toml"', json.dumps(CONFIG.as_posix()))
    text = text.replace('"../RS-Key/', json.dumps(ROOT.as_posix())[:-1] + '/')
    if not CONFIG.exists() or CONFIG.read_text(encoding="utf-8") != text:
        CONFIG.write_text(text, encoding="utf-8")


def verify(graph):
    seen = set()
    for package in graph["packages"]:
        name = package["name"]
        if name in {"rsk-emu", "rsk-emu-chip", "rsk-native"}:
            continue
        if name.startswith("rsk-"):
            folder = "crates"
        elif name in FORKS:
            folder = "third_party"
        else:
            continue
        path = ROOT / folder / name / "Cargo.toml"
        if package["source"] is not None or Path(package["manifest_path"]).resolve() != path:
            raise SystemExit(f"{name} must come from {path}")
        if os.environ.get("CI"):
            print(f"{name}: {path}", file=sys.stderr)
        seen.add(name)
    if not (FORKS | {"rsk-device", "rsk-ui", "rsk-usb", "rsk-phy"}) <= seen:
        raise SystemExit("incomplete firmware graph")
    for lock in (ROOT / "Cargo.lock", LOCK):
        sources = {p["source"] for p in tomllib.loads(lock.read_text(encoding="utf-8"))["package"]
                   if p.get("source", "").startswith("git+https://github.com/embassy-rs/embassy?")}
        if lock == ROOT / "Cargo.lock":
            firmware = sources
        elif len(sources) != 1 or sources != firmware:
            raise SystemExit("emulator and firmware Embassy revisions differ")
    print(f"emulator {APP}, {len(seen)} local firmware packages from {ROOT}", file=sys.stderr)


def main(arguments):
    if os.environ.get("GITHUB_ACTIONS") == "true":
        emu_source.verify_ci(ROOT, APP)
    configure()
    if os.environ.get("CI"):
        firmware = os.environ.get("GITHUB_SHA", "local")
        emulator = os.environ.get("RSK_EMU_REVISION", "local")
        print(f"RS-Key {firmware} at {ROOT}, rsk-emu {emulator} at {APP}", file=sys.stderr)
    env = dict(os.environ, CARGO_TARGET_DIR=str(TARGET))
    config = ["--config", str(CONFIG)]
    host = subprocess.check_output(["rustc", "--print", "host-tuple"], text=True).strip()
    metadata = ["cargo", "metadata", *config, "--format-version", "1", "--filter-platform", host]
    graph = subprocess.check_output(metadata, cwd=APP, env=env)
    verify(json.loads(graph))
    if arguments == ["source"]:
        print(APP)
        return 0
    if not arguments:
        return 0
    if arguments[0] not in ("metadata", "build", "check", "test", "clippy", "doc", "tree"):
        raise SystemExit("unsupported emulator command")
    # External Cargo commands such as clippy lose options preceding their name.
    command = ["cargo", arguments[0], *config, *arguments[1:]]
    return subprocess.call(command, cwd=APP, env=env)


if __name__ == "__main__":
    sys.exit(main(sys.argv[1:]))
