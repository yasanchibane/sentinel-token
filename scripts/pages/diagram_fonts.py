# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
"""Give SVG diagrams the fonts and selected colours of the surrounding book."""

import re
from base64 import b64encode
from pathlib import Path

DARK = re.compile(r"@media\s*\(prefers-color-scheme:\s*dark\)")
IMAGE = re.compile(r'<img\b[^>]*?\bsrc="(?P<path>(?:\.\./)*images/[^"]+\.svg)"[^>]*>')


def font_face(family, path):
    data = b64encode(path.read_bytes()).decode("ascii")
    return (
        f"@font-face{{font-family:'{family}';font-weight:100 900;"
        f"src:url(data:font/woff2;base64,{data}) format('woff2')}}"
    )


def main():
    fonts = Path("assets/theme/fonts")
    sans = font_face("Geist", fonts / "geist.woff2")
    mono = font_face("Geist Mono", fonts / "geist-mono.woff2")
    book = Path("book")
    diagrams = set()
    graph = None
    for path in sorted((book / "images").rglob("*.svg")):
        svg = path.read_text()
        if "Geist" not in svg or "@font-face" in svg:
            continue
        # An SVG in an img cannot load the document's fonts or external styles.
        faces = sans + (mono if "Geist Mono" in svg else "")
        styled = svg.replace("<style>", "<style>" + faces, 1)
        path.write_text(styled)

        # Standalone SVGs follow the system. The book can override the system
        # theme, including in browsers that cache an SVG in its initial colours.
        if not DARK.search(styled):
            continue
        diagrams.add(path.relative_to(book).as_posix())
        for theme, media in (("dark", "all"), ("light", "not all")):
            path.with_suffix(f".{theme}.svg").write_text(DARK.sub("@media " + media, styled))
        if path.name == "crate-graph.svg":
            graph = "data:image/svg+xml;base64," + b64encode(svg.encode()).decode("ascii")

    def picture(match):
        src = match["path"]
        if src.lstrip("./") not in diagrams:
            return match[0]
        stem = src.removesuffix(".svg")
        image = match[0].replace(f'src="{src}"', f'src="{stem}.light.svg"', 1)
        return (f'<picture><source media="(prefers-color-scheme: dark)" '
                f'srcset="{stem}.dark.svg">{image}</picture>')

    for page in book.rglob("*.html"):
        html = page.read_text()
        # The assurance preprocessor supplies the same graph as a data URL.
        content = html.replace(graph, "images/crate-graph.svg") if graph else html
        themed = IMAGE.sub(picture, content)
        if themed != html:
            page.write_text(themed)


if __name__ == "__main__":
    main()
