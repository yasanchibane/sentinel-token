// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

import assert from "node:assert/strict"
import {readFile} from "node:fs/promises"
import {Library} from "@rs-key/sdk"

const contract = JSON.parse(await readFile(new URL("library.json", import.meta.url), "utf8"))
assert.ok(contract.variants.length)
for (const {backend, board, panel} of contract.variants) {
  const library = await Library.temporary({launcher: process.argv[2]})
  try {
    const key = await library.create("board", {backend, board})
    const owner = await key.start({exportOnly: true, offline: true})
    try {
      const status = await owner.device.status()
      assert.equal(status.backend, backend)
      assert.equal(status.panel, panel)
      assert.equal(status.fault, false)
      if (panel) {
        await owner.device.selection("onboarding").wait()
        assert.equal((await owner.device.frame()).length, contract.frame_bytes)
      }
    } finally { await owner.close() }
  } finally { await library.close() }
}
