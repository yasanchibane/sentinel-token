# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors

# Sourced by scripts/check.sh and scripts/check-assurance.sh after their `set`
# line and their `cd` to the root: the row helper, the signal verdicts and the
# pytest base. It runs no row itself.

# The EXIT trap check.sh sets already runs on a fatal signal (measured), so these
# are for the verdict, not the cleanup: without the INT one, a SIGINT delivered
# to the runner alone lets the interrupted run report rc 0.
trap 'exit 129' HUP
trap 'exit 130' INT
trap 'exit 143' TERM

# The temp a runner makes with no `mktemp` in it: pytest's `tmp_path` lives
# under $TMPDIR, and `nix develop` hands every invocation a FRESH
# /tmp/nix-shell.XXXXXX it never removes — so pytest's own "keep the last three
# runs" retention never meets a previous run, and every gate leaves its scratch
# behind for good. 361 orphaned bases and 8.9 GB in one day; 351 MB of that per
# run is the gate-scripts row, spread over ~1400 directories with no fat one to
# slim. Same volume-to-zero as check.sh's mktemp sites.
#
# A pinned --basetemp is removed and recreated by pytest at startup, so a row
# holds one run instead of every run. It must not be inside the checkout: under
# `target/`, `git rev-parse` answers from RS-Key's own .git and test_verdict_gate's
# "git cannot answer here" case goes red (measured, 1788 of 1789). pytest makes the
# leaf, not its parents. It wipes what it is pointed at, so each row gets a leaf
# and each checkout a base: one per user let one worktree's gate wipe another's.
GATE_PYTEST_TMP="${XDG_CACHE_HOME:-$HOME/.cache}/rs-key/pytest/$(git rev-parse --show-toplevel | git hash-object --stdin | cut -c1-12)"
mkdir -p "$GATE_PYTEST_TMP"
# A passing test's directory goes as it passes, a failing one's stays — the only
# kind anybody opens. 351 MB → 1 MB on the gate-scripts row, which is what keeps a
# base in a cache directory nobody thinks to sweep from becoming a hoard.
GATE_PYTEST_KEEP=(-o tmp_path_retention_policy=failed)

# Leave small hosts in-process. Each worker also starts subprocesses and holds
# the collected suite in memory. RSK_TEST_JOBS=0 forces the serial path.
slots=$(python scripts/checks/gate_resources.py)
jobs=${RSK_TEST_JOBS:-$((slots < 2 ? 0 : slots > 4 ? 4 : slots))}
if [[ ${RSK_GATE_OVERLAP:-0} == 1 && -z ${RSK_TEST_JOBS:-} ]] && (( slots >= 16 )); then
  jobs=8
fi
if ! [[ "$jobs" =~ ^[0-9]+$ ]]; then
  echo "RSK_TEST_JOBS must be a non-negative integer" >&2
  exit 2
fi
GATE_PYTEST_POOL=(-n "$jobs" --max-worker-restart=0)

run() {
  local name=$1 start=$SECONDS rc
  echo; echo "== $name =="; shift
  "$@"
  rc=$?
  printf 'Completed %s in %ds\n' "$name" "$((SECONDS - start))"
  return "$rc"
}

# Keep the existing worker limits on small hosts and serial runs.
gate_overlap() {
  [[ ${RSK_GATE_OVERLAP:-0} == 1 ]] || return 1
  [[ $jobs =~ ^[234]$ && $slots -ge 8 || $jobs == 8 && $slots -ge 16 ]]
}

# One independent row at a time. The parent owns the log and all scratch paths.
gate_pid=
gate_start() {
  gate_log=$1
  shift
  set -m
  "$@" >"$gate_log" 2>&1 &
  gate_pid=$!
  set +m
}

gate_join() {
  local status=0
  wait "$gate_pid" || status=$?
  gate_pid=
  cat "$gate_log"
  return "$status"
}

gate_stop() {
  if [[ -n ${gate_pid:-} ]]; then
    kill -TERM -- "-$gate_pid" 2>/dev/null || true
    wait "$gate_pid" 2>/dev/null || true
  fi
}
