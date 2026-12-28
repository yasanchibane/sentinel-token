# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors

"""Use the same emulator tree for Cargo and the formal source citations."""

import json
import os
from pathlib import Path
import subprocess


def checkout(root):
    sibling = root.parent / "rsk-emu"
    source = os.environ.get("RSK_EMU_SOURCE")
    if not source and (os.environ.get("CI") or not sibling.is_dir()):
        source = os.environ.get("RSK_EMU_PIN")
        if not source:
            raise SystemExit("use nix develop or set RSK_EMU_SOURCE to the emulator checkout")
    return Path(source or sibling).resolve()


def verify_ci(root, app):
    lock = json.loads((root / "flake.lock").read_text(encoding="utf-8"))
    nodes = lock["nodes"]
    pin = nodes[nodes[lock["root"]]["inputs"]["rsk-emu"]]["locked"]
    if (pin["type"], pin["owner"], pin["repo"]) != ("github", "RS-Key", "rsk-emu"):
        raise SystemExit("unexpected emulator source in flake.lock")
    if pin["rev"] != os.environ.get("RSK_EMU_REVISION"):
        raise SystemExit("emulator revision differs from flake.lock")
    if app != Path(os.environ["RSK_EMU_PIN"]).resolve():
        actual = subprocess.check_output(["git", "rev-parse", "HEAD"], cwd=app, text=True).strip()
        if actual != pin["rev"]:
            raise SystemExit("emulator checkout differs from flake.lock")
