# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
"""Book diagrams follow the reader's theme even when the OS prefers another."""

from base64 import b64encode
from pathlib import Path
import runpy


def test_diagram_colours_and_standalone_links(tmp_path, monkeypatch):
    script = Path(__file__).resolve().parents[1] / "pages" / "diagram_fonts.py"
    monkeypatch.chdir(tmp_path)
    fonts = Path("assets/theme/fonts")
    fonts.mkdir(parents=True)
    for name in ("geist", "geist-mono"):
        (fonts / f"{name}.woff2").write_bytes(b"font")

    images = Path("book/images")
    images.mkdir(parents=True)
    svg = ('<svg><style>text { font-family: Geist }'
           '@media (prefers-color-scheme: dark) { text { fill: white } }</style></svg>')
    (images / "board.svg").write_text(svg)
    (images / "crate-graph.svg").write_text(svg)
    chapter = Path("book/guide/board.html")
    chapter.parent.mkdir()
    link = '<a href="../images/board.svg">'
    still = '<img src="../images/front.webp">'
    chapter.write_text(link + '<img alt="Board" src="../images/board.svg"></a>' + still)
    graph = "data:image/svg+xml;base64," + b64encode(svg.encode()).decode()
    architecture = Path("book/architecture.html")
    architecture.write_text(f'<img src="{graph}" alt="Crates">')
    print_book = Path("book/print.html")
    print_book.write_text(architecture.read_text())

    runpy.run_path(str(script), run_name="__main__")

    assert "@media (prefers-color-scheme: dark)" in (images / "board.svg").read_text()
    html = chapter.read_text()
    assert html.startswith(link + "<picture>") and html.endswith("</picture></a>" + still)
    assert 'srcset="../images/board.dark.svg"' in html
    assert '<img alt="Board" src="../images/board.light.svg">' in html
    for name in ("board", "crate-graph"):
        for theme, media in (("dark", "all"), ("light", "not all")):
            data = (images / f"{name}.{theme}.svg").read_text()
            assert "@font-face" in data and f"@media {media} " in data
            assert "prefers-color-scheme" not in data
    assert 'src="images/crate-graph.light.svg"' in architecture.read_text()
    assert 'srcset="images/crate-graph.dark.svg"' in architecture.read_text()
    assert print_book.read_text() == architecture.read_text()
