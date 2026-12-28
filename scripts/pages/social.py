# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
"""Add link previews to mdBook pages, including books built from older tags."""

from html import escape, unescape
import json
from pathlib import Path
import re
import shutil
import sys
from urllib.parse import quote

ART = Path(__file__).resolve().parents[2] / "assets/social"
DESCRIPTIONS = {
    "docs": "Read the setup guides and technical reference for RS-Key USB security keys.",
    "display": "Check the site and account on the touchscreen before you approve a sign-in.",
    "emulator": "Test your application with a virtual USB security key on Linux, macOS or Windows.",
    "sdk": "Control the RS-Key emulator from Python or TypeScript tests.",
}
ALT = {
    "docs": "RS-Key firmware documentation and a Waveshare RP2350-One board.",
    "display": "RS-Key trusted display with a sign-in request.",
    "emulator": "RS-Key Emulator guide and the virtual touchscreen.",
    "sdk": "RS-Key SDK reference with calls to deny a request and press the virtual button.",
}


def cover(chapter):
    if chapter == "guides/display.html":
        return "display"
    if chapter in ("emulator/sdk.html", "emulator/ci.html") or chapter.startswith(
        ("emulator/sdk/", "emulator/ci/")
    ):
        return "sdk"
    if chapter.startswith("emulator/"):
        return "emulator"
    return "docs"


def description(body, key):
    # Use complete sentences from the opening paragraph when the chapter has one.
    lead = re.search(r"</h1>\s*<p>(.*?)</p>", body, re.DOTALL)
    if lead:
        text = unescape(re.sub(r"<[^>]*>", "", lead[1]))
        text = " ".join(text.split())
        sentences = re.match(r".{32,190}[.?!](?= |$)", text)
        if sentences:
            return escape(sentences[0])
    return DESCRIPTIONS[key]


def annotate(page, chapter, url, base):
    html = page.read_text(encoding="utf-8")
    head, end, body = html.partition("</head>")
    if not end or 'property="og:image"' in head:
        return
    match = re.search(r"<title>(.*?)</title>", head, re.DOTALL)
    if not match:
        raise ValueError(f"No title in {page}")
    title = escape(unescape(match[1].strip()))
    if chapter == "index.html":
        title = "RS-Key documentation"
    elif chapter == "emulator/overview.html":
        title = "RS-Key Emulator"
    key = cover(chapter)
    image = f"{base}social/{key}.png"
    summary = DESCRIPTIONS[key] if key == "display" else description(body, key)
    tags = f"""  <meta property="og:site_name" content="RS-Key Docs">
  <meta property="og:type" content="article">
  <meta property="og:url" content="{url}">
  <meta property="og:title" content="{title}">
  <meta property="og:description" content="{summary}">
  <meta property="og:image" content="{image}">
  <meta property="og:image:type" content="image/png">
  <meta property="og:image:width" content="1200">
  <meta property="og:image:height" content="630">
  <meta property="og:image:alt" content="{ALT[key]}">
  <meta name="twitter:card" content="summary_large_image">
  <meta name="twitter:title" content="{title}">
  <meta name="twitter:description" content="{summary}">
  <meta name="twitter:image" content="{image}">
  <meta name="twitter:image:alt" content="{ALT[key]}">
"""
    page.write_text(head + tags + end + body, encoding="utf-8")


def main(site):
    manifest = site / "versions.json"
    versions = json.loads(manifest.read_text(encoding="utf-8")) if manifest.exists() else {}
    base = "https://docs.rskey.dev" + quote(versions.get("base", "/"))
    prefixes = [v["path"] for v in versions.get("versions", []) if v["path"]]
    (site / "social").mkdir(exist_ok=True)
    for key in DESCRIPTIONS:
        shutil.copyfile(ART / f"{key}.png", site / f"social/{key}.png")
    for page in site.rglob("*.html"):
        if page.name in ("404.html", "toc.html"):
            continue
        path = page.relative_to(site).as_posix()
        # A version belongs in the shared URL but does not change the chapter's artwork.
        prefix = next((p for p in prefixes if path.startswith(p)), "")
        chapter = path.removeprefix(prefix)
        url = base + quote(prefix if chapter == "index.html" else path)
        annotate(page, chapter, url, base)


if __name__ == "__main__":
    main(Path(sys.argv[1]))
