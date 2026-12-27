# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
"""Give SVG images in the built book the same fonts as the surrounding page."""

from base64 import b64encode
from pathlib import Path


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
    for path in (book / "images").rglob("*.svg"):
        svg = path.read_text()
        if "Geist" not in svg or "@font-face" in svg:
            continue
        # An SVG in an img cannot load the document's fonts or external styles.
        faces = sans + (mono if "Geist Mono" in svg else "")
        styled = svg.replace("<style>", "<style>" + faces, 1)
        path.write_text(styled)

        # The assurance preprocessor also embeds this exact SVG as a data URL.
        if path.name == "crate-graph.svg":
            original = b64encode(svg.encode()).decode("ascii")
            embedded = b64encode(styled.encode()).decode("ascii")
            for page in (book / "architecture.html", book / "print.html"):
                html = page.read_text()
                if original in html:
                    page.write_text(html.replace(original, embedded))


if __name__ == "__main__":
    main()
