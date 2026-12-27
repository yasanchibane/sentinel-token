// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

(() => {
    if (!document.querySelector(".mermaid")) return

    mermaid.initialize({
        startOnLoad: false,
        theme: "base",
        fontFamily: "Geist, system-ui, sans-serif",
        flowchart: {
            curve: "linear",
            padding: 12,
            nodeSpacing: 30,
            rankSpacing: 44,
            subGraphTitleMargin: { top: 10, bottom: 14 },
        },
        // Mermaid computes its palette from literal colors. Keep the SVG tied to the page theme.
        themeCSS: `
            & { fill: var(--ink) }
            .node :is(rect, circle, ellipse, polygon, path) { fill: var(--surface); stroke: var(--edge) }
            .cluster rect { fill: transparent; stroke: var(--edge) }
            .cluster-label span, .cluster-label p { color: var(--action) }
            .label, .label text, span { color: var(--ink); fill: var(--ink) }
            .edgeLabel, .edgeLabel p, .edgeLabel rect { background-color: var(--paper) }
            .edgeLabel rect { fill: var(--paper) }
            .labelBkg { background-color: color-mix(in srgb, var(--paper) 50%, transparent) }
            .flowchart-link, .messageLine0, .messageLine1 { stroke: var(--wire) }
            .marker, .marker.cross, #arrowhead path, #crosshead path { stroke: var(--wire); fill: var(--wire) }
            .actor, .labelBox { stroke: var(--outline); fill: var(--active) }
            .actor-line { stroke: var(--guide); fill: var(--active) }
            .loopLine { stroke: var(--outline); fill: var(--outline) }
            .note { stroke: var(--outline); fill: var(--control) }
            text.actor > tspan, .messageText, .labelText, .labelText > tspan,
            .loopText, .loopText > tspan, .noteText, .noteText > tspan { fill: var(--ink) }
        `,
    })
    document.fonts.ready.then(() => mermaid.run({
        querySelector: "pre.mermaid",
        postRenderCallback(id) {
            const svg = document.getElementById(id)
            // Only replace ordinary arrowheads. Other markers carry protocol meaning.
            for (const marker of svg.querySelectorAll('marker[id$="-pointEnd"], marker[id$="-pointStart"], marker#arrowhead')) {
                const path = marker.querySelector("path")
                if (!path) continue
                path.setAttribute("d", marker.id.endsWith("Start") ? "M8 1 2 5 8 9" : "M2 1 8 5 2 9")
                path.style.cssText = `fill:none;stroke:var(--wire);stroke-width:1.55;stroke-linecap:round;stroke-linejoin:round`
            }
            // Centered group titles overlap connectors entering from above.
            for (const group of svg.querySelectorAll(".cluster")) {
                const title = group.querySelector(".cluster-label")
                const box = group.querySelector("rect")
                if (title && box) {
                    title.setAttribute("transform", `translate(${box.x.baseVal.value + 16} ${box.y.baseVal.value + 8})`)
                }
            }
        },
    }))
})()
