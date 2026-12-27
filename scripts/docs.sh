#!/usr/bin/env bash
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors

# Build, preview, or link-check the documentation site (mdBook + Mermaid).
# Run inside the dev shell:
#   nix develop -c ./scripts/docs.sh serve    # live preview at localhost:3000
#   nix develop -c ./scripts/docs.sh build    # render the site into book/
#   nix develop -c ./scripts/docs.sh check    # build + offline broken-link check
set -euo pipefail
cd "$(dirname "$0")/.."

# mdbook-mermaid writes the (gitignored) mermaid.min.js / mermaid-init.js next to
# book.toml. Idempotent: it leaves book.toml untouched when the config is already
# present (it is, see book.toml), so this never dirties the tree.
ensure_mermaid() { mdbook-mermaid install . >/dev/null; }

prepare_manual() {
  local source="${RSK_EMU_PIN:-}"
  if [[ -z "${CI:-}" && -n "${RSK_EMU_SOURCE:-}" ]]; then
    source="$RSK_EMU_SOURCE"
  fi
  if [[ -z "$source" ]]; then
    # Pages builds each tag in its own worktree, outside the dev shell.
    source=$(nix eval --raw --impure --no-write-lock-file --expr \
      '(builtins.getFlake (toString ./.)).inputs.rsk-emu.outPath')
  fi
  manual=$(mktemp -d)
  trap 'rm -rf "$manual"' EXIT
  python3 scripts/pages/manual.py "$source" "$manual"
  export MDBOOK_BOOK__SRC="$manual"
}

build_book() {
  prepare_manual
  ensure_mermaid
  mdbook build
  # The live preview adjusts edit links in docs.js. Static pages also work without JS.
  find book/emulator -name '*.html' -exec perl -pi -e \
    's|/RS-Key/RS-Key/edit/main/docs/emulator/|/RS-Key/rsk-emu/edit/main/docs/emulator/|g' {} +
  # Preserve the standalone image URL alongside the embedded diagram.
  python3 scripts/checks/crate_graph.py > book/images/crate-graph.svg
  python3 scripts/pages/diagram_fonts.py
  # The versioned site adds previews once, after assembling all releases.
  if [[ -z "${MDBOOK_OUTPUT__HTML__SITE_URL:-}" ]]; then
    python3 scripts/pages/social.py book
  fi
}

cmd="${1:-build}"
case "$cmd" in
  serve)
    prepare_manual
    ensure_mermaid
    mdbook serve --open
    ;;
  build)
    build_book
    echo "Built site -> book/  (open book/index.html)"
    ;;
  check)
    build_book
    # Offline: resolves relative links against files on disk, skips web URLs.
    lychee --offline --no-progress README.md "$manual/**/*.md"
    echo "Docs build + link check OK"
    ;;
  *)
    echo "usage: $0 <serve|build|check>" >&2
    exit 2
    ;;
esac
