# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
"""Verify the HTML a link unfurler sees without running browser scripts."""

import json
from pathlib import Path
import subprocess
import sys

import pytest

SCRIPT = Path(__file__).resolve().parents[1] / "pages/social.py"


@pytest.mark.parametrize(
    "path, card",
    [
        ("v1.2.3/guides/display.html", "display"),
        ("develop/emulator/install/linux.html", "emulator"),
        ("emulator/sdk.html", "sdk"),
        ("emulator/sdk/python.html", "sdk"),
        ("releases.html", "docs"),
    ],
)
def test_chapter_metadata(tmp_path, path, card):
    versioned = {"base": "/book/", "versions": [{"path": "v1.2.3/"}, {"path": "develop/"}]}
    (tmp_path / "versions.json").write_text(json.dumps(versioned))
    page = tmp_path / path
    page.parent.mkdir(parents=True, exist_ok=True)
    page.write_text("<head><title>Keys &amp; &quot;tests&quot;</title></head><body>Text</body>")
    subprocess.run([sys.executable, SCRIPT, tmp_path], check=True)
    html = page.read_text()
    base = "https://docs.rskey.dev/book/"
    image = f"social/{card}.png"
    assert f'property="og:url" content="{base}{path}"' in html
    assert 'property="og:title" content="Keys &amp; &quot;tests&quot;"' in html
    assert f'property="og:image" content="{base}{image}"' in html
    assert f'name="twitter:image" content="{base}{image}"' in html
    assert (tmp_path / image).is_file()
    assert html.endswith("</head><body>Text</body>")


def test_standalone_book(tmp_path):
    page = tmp_path / "index.html"
    page.write_text("<head><title>Introduction - RS-Key</title></head>")
    subprocess.run([sys.executable, SCRIPT, tmp_path], check=True)
    html = page.read_text()
    assert 'property="og:url" content="https://docs.rskey.dev/"' in html
    assert 'property="og:title" content="RS-Key documentation"' in html
    assert 'name="twitter:card" content="summary_large_image"' in html


def test_chapter_intro(tmp_path):
    page = tmp_path / "guide.html"
    page.write_text(
        "<head><title>Test</title></head><body><h1>Introduction</h1>\n"
        "<p>Use <code>rsk</code> to inspect the key &amp; check its status. "
        + "More details " * 20
        + "follow.</p></body>"
    )
    subprocess.run([sys.executable, SCRIPT, tmp_path], check=True)
    html = page.read_text()
    summary = "Use rsk to inspect the key &amp; check its status."
    assert f'property="og:description" content="{summary}"' in html
    assert f'name="twitter:description" content="{summary}"' in html
