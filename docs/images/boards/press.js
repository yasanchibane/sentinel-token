// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

// Project along the pointer ray only on press. The nearest triangle distinguishes
// the case from the LCD, drilled holes and empty space without a GPU readback.
export function boardSurface(canvas, [distance, fx, fy], vertices, indices, boot) {
  const points = new Float32Array(vertices.length / 5 * 3)

  return (event, matrix, lift, scale) => {
    const box = canvas.getBoundingClientRect()
    const u = ((event.clientX - box.left) / box.width - 0.5) / (fx * scale)
    const v = (0.5 - (event.clientY - box.top) / box.height - lift / 2) / (fy * scale)
    const m = matrix.toFloat32Array()
    let width = 0, height = 0
    for (let i = 0, j = 0; i < vertices.length; i += 5, j += 3) {
      const x = vertices[i] / 500, y = vertices[i + 1] / 500, z = vertices[i + 2] / 500
      const px = m[0] * x + m[4] * y + m[8] * z
      const py = m[1] * x + m[5] * y + m[9] * z
      const depth = distance - (m[2] * x + m[6] * y + m[10] * z)
      width = Math.max(width, Math.abs(px))
      height = Math.max(height, Math.abs(py))
      points[j] = px - u * depth
      points[j + 1] = py - v * depth
      points[j + 2] = depth
    }

    let nearest = Infinity, panel = false
    for (let i = 0; i < indices.length; i += 3) {
      const a = indices[i] * 3, b = indices[i + 1] * 3, c = indices[i + 2] * 3
      // Signed areas give the barycentric weights at the origin of the projected ray.
      const wa = points[b] * points[c + 1] - points[c] * points[b + 1]
      const wb = points[c] * points[a + 1] - points[a] * points[c + 1]
      const wc = points[a] * points[b + 1] - points[b] * points[a + 1]
      if (Math.min(wa, wb, wc) < 0 && Math.max(wa, wb, wc) > 0) continue
      const area = wa + wb + wc
      if (!area) continue
      const depth = (wa * points[a + 2] + wb * points[b + 2] + wc * points[c + 2]) / area
      if (depth < nearest) {
        nearest = depth
        // Only the LCD sets the sign bit of this packed Int16 (255 vs metallic 0–127).
        panel = vertices[indices[i] * 5 + 4] < 0
      }
    }
    if (panel || nearest === Infinity) return
    const x = u * nearest, y = v * nearest, z = distance - nearest
    const hit = { x: x / width, y: y / height, boot: false }
    if (boot) {
      // The orientation is a rotation. Its transpose gives the hit in board millimetres.
      const localX = m[0] * x + m[1] * y + m[2] * z
      const localY = m[4] * x + m[5] * y + m[6] * z
      const localZ = m[8] * x + m[9] * y + m[10] * z
      hit.boot = localZ > 2 && Math.abs(localX - boot.x) < 1.8 && Math.abs(localY - boot.y) < 2.3
    }
    return hit
  }
}

export function boardPress() {
  // Match the playground's short tap, spring frequency and damping ratio.
  const frequency = 21, damping = 0.32
  const at = [0, 0, 0, 0], speed = [0, 0, 0, 0]
  let target, held = false, hold = 0, light = 0
  return {
    get moving() { return !!target },
    get tilt() { return -at[1] * 0.1 },
    get turn() { return at[0] * 0.1 },
    get scale() { return 1 - at[2] * 0.018 },
    get travel() { return Math.min(1, Math.max(0, at[3])) * 0.5 },
    get led() { return Math.min(1, light / 350) },
    start(point) {
      if (!point) return
      target = [point.x, point.y, 1, Number(point.boot)]
      held = true
      hold = 90
    },
    release(cancel) {
      if (held && !cancel && target[3]) light = 540
      held = false
      if (cancel) hold = 0
    },
    reset() {
      target = null
      light = 0
      at.fill(0)
      speed.fill(0)
      held = false
      hold = 0
    },
    step(ms) {
      if (!target) return
      light = Math.max(0, light - ms)
      // Small substeps keep the spring stable on a slow frame.
      for (let left = ms; left > 0; left -= 4) {
        const dt = Math.min(4, left)
        for (let i = 0; i < at.length; i++) {
          const goal = held || hold > 0 ? target[i] : 0
          const force = frequency ** 2 * (goal - at[i]) - 2 * damping * frequency * speed[i]
          speed[i] += force * dt / 1000
          at[i] += speed[i] * dt / 1000
        }
        hold -= dt
      }
      if (!held && !light && hold <= 0 && at.every((value, i) => Math.abs(value) < 0.002 && Math.abs(speed[i]) < 0.02)) {
        this.reset()
      }
    },
  }
}
