// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

;(() => {
  if (document.body.classList.contains('print-book')) return

  // Keep the table as the readable version on GitHub, in print and without JavaScript.
  function cases(box, index) {
    const table = box.querySelector('table')
    if (!table?.tHead || box.querySelectorAll('table').length !== 1) return
    const rows = [...table.tBodies[0].rows]
    if (!rows.length || rows.some(row => row.cells.length !== table.tHead.rows[0].cells.length)) return
    const panel = document.createElement('div')
    panel.className = 'session emu-cases'
    panel.innerHTML = `
      <fieldset><legend></legend><div class="case-buttons"></div></fieldset>
      <div class="case-result" aria-live="polite" aria-atomic="true"></div>`
    panel.querySelector('legend').textContent = box.dataset.cases
    const buttons = panel.querySelector('.case-buttons')
    const result = panel.querySelector('.case-result')

    function select(row) {
      result.replaceChildren()
      for (const cell of [...row.cells].slice(1)) {
        const part = document.createElement('div')
        part.className = 'case-part'
        const header = document.createElement('span')
        header.textContent = table.tHead.rows[0].cells[cell.cellIndex].textContent
        const text = document.createElement('div')
        text.append(...cell.cloneNode(true).childNodes)
        for (const snippet of text.querySelectorAll('code')) {
          if (!snippet.textContent.includes('--')) continue
          const words = snippet.textContent.split(' ')
          snippet.replaceChildren()
          for (const word of words) {
            if (snippet.childNodes.length) snippet.append(' ')
            const token = document.createElement('span')
            token.textContent = word
            snippet.append(token)
          }
        }
        part.append(header, text)
        result.append(part)
      }
    }

    for (const row of rows) {
      const label = document.createElement('label')
      const radio = document.createElement('input')
      radio.type = 'radio'
      radio.name = 'example-' + index
      radio.checked = row === rows[0]
      radio.addEventListener('change', () => select(row))
      label.append(radio, row.cells[0].textContent)
      buttons.append(label)
    }
    select(rows[0])
    box.after(panel)
    box.hidden = true
  }

  // Search the rendered reference so new commands and options appear automatically.
  function lookup(box) {
    const items = []
    let target
    for (const element of document.querySelectorAll('main h2, main h3, main tbody tr')) {
      if (element.id && element.matches('h2, h3')) target = element
      if (target && element.cells && !element.closest('[data-cases]')) {
        items.push({ row: element, target })
      }
    }
    box.className = 'session emu-lookup'
    box.innerHTML = `
      <label>Find a command or option
        <input type="search" placeholder="Try snapshot, --profile or timeout" autocomplete="off" spellcheck="false">
      </label>
      <div role="status"></div>
      <ul></ul>`
    const input = box.querySelector('input')
    const results = box.querySelector('ul')
    input.addEventListener('input', () => {
      const term = input.value.toLowerCase().trim().replace(/^rsk-emu\s+/, '')
      const matches = term ? items.filter(({ row }) => row.textContent.toLowerCase().includes(term)) : []
      const direct = ({ row }) => row.cells[0].textContent.toLowerCase().includes(term)
      matches.sort((a, b) => Number(direct(b)) - Number(direct(a)))
      document.querySelector('main .found-command')?.classList.remove('found-command')
      results.replaceChildren()
      for (const { row, target } of matches) {
        const item = document.createElement('li')
        const link = document.createElement('a')
        link.href = '#' + target.id
        link.textContent = row.cells[0].textContent
        link.addEventListener('click', () => {
          document.querySelector('main .found-command')?.classList.remove('found-command')
          row.classList.add('found-command')
          requestAnimationFrame(() => row.scrollIntoView({ block: 'center' }))
        })
        item.append(link, document.createTextNode(row.cells[row.cells.length - 1].textContent))
        results.append(item)
      }
      box.querySelector('[role=status]').textContent = !term ? '' : matches.length
        ? matches.length + (matches.length === 1 ? ' match' : ' matches')
        : 'No matches. Try a shorter command or flag.'
    })
  }
  document.querySelectorAll('main [data-cases]').forEach(cases)
  const search = document.querySelector('main [data-command-search]')
  if (search) lookup(search)
})()
