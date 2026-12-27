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
    for source, folder in (
        (root / "docs", dest),
        (emulator / "docs/emulator", dest / "emulator"),
        (emulator / "docs/images/emulator", dest / "images/emulator"),
    ):
        # Live symlinks let mdbook serve watch edits in both checkouts.
        shutil.copytree(source, folder, copy_function=os.symlink, dirs_exist_ok=folder == dest)
    summary = dest / "SUMMARY.md"
    content = local_links(summary.read_text(), summary.name)
    summary.unlink()
    summary.write_text(content)
    for link in re.findall(r"\]\((emulator/[^)]+\.md)\)", content):
        if not (dest / link).is_file():
            raise SystemExit(f"missing emulator chapter: {link}")


if __name__ == "__main__":
    assemble(Path.cwd(), Path(sys.argv[1]).resolve(), Path(sys.argv[2]))
