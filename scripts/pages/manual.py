# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
"""Assemble the versioned manual without writing into either source tree."""

import os
from pathlib import Path
import re
import shutil
import sys


def local_links(text, chapter):
    # GitHub needs public links between repositories. Keep readers on their
    # selected version when both chapters are in the same book.
    def relative(match):
        target = Path(match[1] + ".md")
        return "](" + os.path.relpath(target, Path(chapter).parent).replace(os.sep, "/")

    return re.sub(r"\]\(https://docs\.rskey\.dev/([a-z0-9/-]+)\.html(?=[#)])", relative, text)


def assemble(root, emulator, dest):
    dest.mkdir(parents=True, exist_ok=True)
    for source, folder in (
        (root / "docs", dest),
        (emulator / "docs/emulator", dest / "emulator"),
        (emulator / "docs/images/emulator", dest / "images/emulator"),
    ):
        if not source.is_dir():
            raise SystemExit(f"missing manual directory: {source}")
        for path in source.rglob("*"):
            if not path.is_file() or path == root / "docs/SUMMARY.md":
                continue
            target = folder / path.relative_to(source)
            target.parent.mkdir(parents=True, exist_ok=True)
            # Preview edits live. Copy assets without Nix's read-only modes
            # because the site embeds fonts into the rendered SVGs.
            if path.suffix == ".md":
                target.symlink_to(path)
            else:
                shutil.copyfile(path, target)
    summary = dest / "SUMMARY.md"
    content = local_links((root / "docs/SUMMARY.md").read_text(), summary.name)
    summary.write_text(content)
    for link in re.findall(r"\]\((emulator/[^)]+\.md)\)", content):
        if not (dest / link).is_file():
            raise SystemExit(f"missing emulator chapter: {link}")


if __name__ == "__main__":
    assemble(Path.cwd(), Path(sys.argv[1]).resolve(), Path(sys.argv[2]))
