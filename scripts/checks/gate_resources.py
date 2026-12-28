# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
"""Size the local pytest and TLC pools from the same CPU and memory limits."""

import os
from pathlib import Path


def slots(root=Path("/sys/fs/cgroup")):
    """One CPU and two GiB of physical memory per slot."""
    cpus = getattr(os, "process_cpu_count", os.cpu_count)() or 1
    memory = os.sysconf("SC_PHYS_PAGES") * os.sysconf("SC_PAGE_SIZE")
    # Linux may report host resources even when the runner has a cgroup quota.
    if (root / "cpu.max").is_file():
        quota, period = (root / "cpu.max").read_text().split()
        if quota != "max":
            cpus = min(cpus, int(quota) // int(period))
    if (root / "memory.max").is_file():
        limit = (root / "memory.max").read_text().strip()
        if limit != "max":
            memory = min(memory, int(limit))
    return min(cpus, memory // (2 * 1024**3))


if __name__ == "__main__":
    print(slots())
