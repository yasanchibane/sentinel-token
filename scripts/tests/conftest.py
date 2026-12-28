# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors
"""Fail on skipped tests. In either runner also require every mutation
table to be collected and each selected parameter to reach its call.
"""

from __future__ import annotations

from collections import Counter
from pathlib import Path
import sys

import pytest

# Import the same modules each command sees when run by file name.
for folder in ("checks", "formal", "fuzz", "generators", "metrics"):
    sys.path.insert(0, str(Path(__file__).resolve().parents[1] / folder))

#: How many skipped cases `pytest scripts` may report. ZERO — a case that cannot
#: run in a bare checkout is the thing to fix, not the budget: nearly every table
#: under `scripts/` drives its subject over handed-in text or a `tmp_path`
#: fixture. The exception is `test_ct_gate.py`'s image arms, which disassemble
#: the built firmware because the defect they inject is machine code; they ERROR
#: without one rather than skipping, which is the point. It is a PARAMETER of
#: `verdict()` rather than a global a case reads, so both arms are drivable
#: without patching the number the session it runs in is judged by.
SKIP_BUDGET = 0

_SKIPPED: set[str] = set()
_EXPECTED: set[str] = set()
_CALLED: Counter[str] = Counter()
_INCOMPLETE: set[str] = set()
TABLE_FLOOR = 5


def pytest_addoption(parser):
    parser.addini("gate_suite", "Require every case selected by the runner", type="bool", default=False)


@pytest.hookimpl(tryfirst=True)
def pytest_collection_modifyitems(config, items):
    # Capture the intended half before pytest applies any additional filters.
    if not config.getini("gate_suite"):
        return
    selection = config.option.markexpr
    if selection not in {"assurance", "not assurance"}:
        raise pytest.UsageError("gate_suite requires the runner's assurance selection")
    from gate_tables import tables

    folder = Path(__file__).parent
    collected = {table: set() for _, table in tables()}
    for item in items:
        if item.path.parent != folder:
            continue
        if item.path.name in collected:
            collected[item.path.name].add(item.originalname)
        marked = item.get_closest_marker("assurance") is not None
        if marked == (selection == "assurance"):
            _EXPECTED.add(item.nodeid)
    for table, names in sorted(collected.items()):
        if len(names) < TABLE_FLOOR:
            raise pytest.UsageError(
                f"{table}: collected {len(names)} test functions, expected at least {TABLE_FLOOR}"
            )


def verdict(skipped: int, budget: int) -> str | None:
    """The message, or None when the session is inside its budget."""
    if skipped <= budget:
        return None
    return (
        f"pytest scripts: {skipped} skipped case(s) against a budget of"
        f" {budget} — a skipped case asserts nothing and still exits 0, which is"
        " the whole of what the row reads; hand it its subject or delete it"
    )


def pytest_configure(config):
    # The split between the two runners' pytest rows; unregistered, it is a
    # PytestUnknownMarkWarning in every file that carries it.
    config.addinivalue_line(
        "markers",
        "assurance: a table of the TLA+ plumbing or of a registry held against"
        " prose; scripts/check-assurance.sh runs these, scripts/check.sh the rest",
    )


def pytest_runtest_logreport(report):
    if report.when == "call" and not isinstance(report, pytest.SubtestReport):
        _CALLED[report.nodeid] += 1
    # `wasxfail` marks an xfail: a recorded expectation, not a case that quietly
    # did not run. Keyed by nodeid so a phase reported twice counts once.
    if report.skipped and not hasattr(report, "wasxfail"):
        _SKIPPED.add(report.nodeid)


def _missing_or_repeated():
    for nodeid in sorted(_EXPECTED):
        if _CALLED[nodeid] != 1:
            yield ("ran more than once" if _CALLED[nodeid] else "did not run") + f": {nodeid}"
    for worker in sorted(_INCOMPLETE):
        yield f"missing or inconsistent test list from {worker}"


def pytest_terminal_summary(terminalreporter):
    for issue in _missing_or_repeated():
        terminalreporter.write_line(issue)
    message = verdict(len(_SKIPPED), SKIP_BUDGET)
    if message:
        terminalreporter.write_line(message)
        for nodeid in sorted(_SKIPPED):
            terminalreporter.write_line(f"  {nodeid}")


@pytest.hookimpl(optionalhook=True)
def pytest_testnodedown(node, error):
    # Each worker collects the whole suite. Only the controller sees all calls.
    if node.config.getini("gate_suite") and not error:
        expected = set(node.workeroutput.get("gate_expected", ()))
        if not expected or (_EXPECTED and _EXPECTED != expected):
            _INCOMPLETE.add(node.gateway.id)
        _EXPECTED.update(expected)


@pytest.hookimpl(tryfirst=True)
def pytest_sessionfinish(session, exitstatus):
    if hasattr(session.config, "workeroutput"):
        session.config.workeroutput["gate_expected"] = sorted(_EXPECTED)
        return
    # The exit code is what `check.sh` reads, so the budget has to move it —
    # `-rs` output reaches no `run` row's verdict. A session that already failed
    # keeps its own status.
    if exitstatus == 0 and (any(_missing_or_repeated()) or verdict(len(_SKIPPED), SKIP_BUDGET)):
        session.exitstatus = 1
