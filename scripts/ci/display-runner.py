#!/usr/bin/env python3
# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
"""Give the display tests separate copies of the process-wide UI state."""

from collections import Counter
import os
from pathlib import Path
import re
import signal
import subprocess
import sys
import tempfile


def inventory(binary):
    listing = subprocess.check_output([binary, "--list", "--format", "pretty"], text=True)
    names = re.findall(r"^(\S+): test$", listing, re.M)
    total = re.search(r"^(\d+) tests?, 0 benchmarks?$", listing, re.M)
    if not total or len(names) != int(total[1]) or not names or len(set(names)) != len(names):
        raise ValueError("incomplete or duplicate display test list")
    return names


def check(names, output):
    results = re.findall(r"^test (\S+)(?: - should panic)? \.\.\. (ok|ignored)\b", output, re.M)
    finished = re.search(r"^test result: ok\. (\d+) passed; 0 failed; (\d+) ignored;", output, re.M)
    if not finished or Counter(name for name, _ in results) != Counter(names):
        raise ValueError("display test results do not match the requested cases")
    passed = sum(status == "ok" for _, status in results)
    if (passed, len(results) - passed) != tuple(map(int, finished.groups())):
        raise ValueError("display test totals disagree with the individual results")


def run(binary):
    # The longest cases exercise real deadlines. Put them in different
    # processes so a wait holding GLOBALS cannot block the other windows.
    names = inventory(binary)
    deadlines, rest = [], []
    for name in names:
        (deadlines if "real_inactivity_deadline" in name else rest).append(name)
    groups = [pool[i::4] for pool in (deadlines, rest) for i in range(min(4, len(pool)))]
    jobs = []
    with tempfile.TemporaryDirectory() as temp:
        try:
            for index, cases in enumerate(groups):
                path = Path(temp) / str(index)
                with path.open("wb") as stream:
                    proc = subprocess.Popen(
                        [binary, "--format", "pretty", "--test-threads=1", "--exact", *cases],
                        stdout=stream, stderr=subprocess.STDOUT,
                    )
                jobs.append((proc, cases, path))
            for proc, cases, path in jobs:
                status = proc.wait()
                output = path.read_text(errors="replace")
                print(output, end="", flush=True)
                if status:
                    return status if status > 0 else 128 - status
                check(cases, output)
        finally:
            for proc, _, _ in jobs:
                if proc.poll() is None:
                    proc.terminate()
                    proc.wait()
    print(f"Checked {len(names)} display cases across {len(groups)} processes")
    return 0


def interrupted(signum, frame):
    raise SystemExit(128 + signum)


if __name__ == "__main__":
    binary, *args = sys.argv[1:]
    if args or not re.fullmatch(r"rsk_display-[0-9a-f]+", Path(binary).name):
        os.execv(binary, [binary, *args])
    for sig in (signal.SIGHUP, signal.SIGTERM):
        signal.signal(sig, interrupted)
    try:
        sys.exit(run(binary))
    except (OSError, ValueError, subprocess.CalledProcessError) as error:
        sys.exit(f"display runner: {error}")
