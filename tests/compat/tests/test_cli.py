# SPDX-License-Identifier: AGPL-3.0-only
# Copyright (C) 2026 RS-Key contributors

"""Check the pinned CLI against firmware journal records without a device."""

import struct

from rsk import audit


def test_audit_uptime_uses_milliseconds(capsys):
    record = struct.pack("<IIBB10x", 7, 12_300, audit.EVT_RESET, 3)
    audit.print_entries(record)
    header, row = capsys.readouterr().out.splitlines()
    assert header.split()[:4] == ["seq", "uptime", "event", "aux"]
    assert row.split()[:4] == ["7", "12.3s", "RESET", "3"]
