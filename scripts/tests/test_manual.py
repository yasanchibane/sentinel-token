# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
"""Check the shared book with distinct firmware and application checkouts."""

from pathlib import Path

import pytest


@pytest.fixture
def manual(monkeypatch):
    monkeypatch.syspath_prepend(str(Path(__file__).resolve().parents[1] / "pages"))
    import manual

    return manual


def test_book_links_keep_version_and_fragment(manual):
    for chapter, path, expected in (
        ("testing.md", "emulator/cli/first-key", "emulator/cli/first-key.md"),
        ("guides/fido2.md", "emulator/desktop", "../emulator/desktop.md"),
        ("emulator/install/linux.md", "linux", "../../linux.md"),
    ):
        link = f"[Start](https://docs.rskey.dev/{path}.html#start)"
        assert manual.local_links(link, chapter) == f"[Start]({expected}#start)"
    external = "[Source](https://github.com/RS-Key/rsk-emu)"
    assert manual.local_links(external, "index.md") == external


def test_missing_chapter_fails_before_mdbook_can_create_it(manual, tmp_path):
    firmware = tmp_path / "RS-Key"
    app = tmp_path / "rsk-emu"
    (firmware / "docs").mkdir(parents=True)
    (app / "docs/images/emulator").mkdir(parents=True)
    (app / "docs/emulator").mkdir()
    summary = firmware / "docs/SUMMARY.md"
    entry = "- [CLI](https://docs.rskey.dev/emulator/cli.html)\n"
    summary.write_text(entry)
    missing = app / "docs/emulator/cli.md"
    with pytest.raises(SystemExit, match="missing emulator chapter: emulator/cli.md"):
        manual.assemble(firmware, app, tmp_path / "incomplete")
    assert not missing.exists()
    missing.write_text("# CLI")
    screenshot = app / "docs/images/emulator/board.webp"
    screenshot.write_bytes(b"board")
    screenshot.chmod(0o444)
    staged = tmp_path / "complete"
    manual.assemble(firmware, app, staged)
    assert (staged / "SUMMARY.md").read_text() == "- [CLI](emulator/cli.md)\n"
    assert (staged / "emulator/cli.md").read_text() == "# CLI"
    assert (staged / "images/emulator/board.webp").read_bytes() == b"board"
    (staged / "images/emulator/board.webp").write_bytes(b"rendered")
    assert screenshot.read_bytes() == b"board"
    assert summary.read_text() == entry
    assert not (firmware / "docs/emulator").exists()
