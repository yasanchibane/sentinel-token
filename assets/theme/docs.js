// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

(() => {
  const root = document.documentElement
  const appearance = document.querySelector('.appearance')
  const sidebar = document.querySelector('#mdbook-sidebar')
  const menu = document.querySelector('#mdbook-sidebar-toggle')
  const checkbox = document.querySelector('#mdbook-sidebar-toggle-anchor')
  const desktop = matchMedia('(min-width: 960px)')
  const jump = document.querySelector('.jump')
  const edit = document.querySelector('a[rel="edit"]')
  if (edit?.pathname.includes('/docs/emulator/')) {
    edit.href = edit.href.replace('/RS-Key/RS-Key/', '/RS-Key/rsk-emu/')
  }

  // Markdown uses the same warning marker in paragraphs, headings and table cells.
  for (const element of document.querySelectorAll('main blockquote, main td')) {
    if (element.textContent.trimStart().startsWith('⚠')) element.classList.add('warning')
  }

  const darkSources = document.querySelectorAll('main picture source[media="(prefers-color-scheme: dark)"]')
  // print.html rebases img src but leaves sibling srcset paths relative to their chapters.
  const printBook = document.body.classList.contains('print-book')
  if (printBook) {
    for (const source of darkSources) source.srcset = source.srcset.replace(/^(?:\.\.\/)+/, '')
  }
  // Use the example itself so downloaded files match this version of the book.
  for (const link of document.querySelectorAll('main a[data-example]')) {
    const code = document.getElementById(link.dataset.example)?.querySelector('pre code')
    if (!code || printBook) continue
    link.download = link.textContent
    link.href = 'data:text/plain;charset=utf-8,' + encodeURIComponent(code.textContent)
  }

  function reflectTheme() {
    const dark = root.classList.contains('ayu')
    appearance.setAttribute('aria-pressed', dark)
    // GitHub follows the system. The book can override it with a saved theme.
    for (const source of darkSources) {
      source.media = dark ? 'all' : 'not all'
    }
  }
  appearance.addEventListener('click', () => {
    const theme = root.classList.contains('ayu') ? 'light' : 'ayu'
    const change = () => document.getElementById('mdbook-theme-' + theme).click()
    if (document.startViewTransition && matchMedia('(prefers-reduced-motion: no-preference)').matches) {
      const box = appearance.getBoundingClientRect()
      root.style.setProperty('--theme-origin', `${box.left + box.width / 2}px ${box.top + box.height / 2}px`)
      document.startViewTransition(change)
    } else {
      change()
    }
  })
  new MutationObserver(reflectTheme).observe(root, { attributes: true, attributeFilter: ['class'] })
  reflectTheme()

  function setMenu(open) {
    checkbox.checked = open
    checkbox.dispatchEvent(new Event('change'))
  }
  checkbox.checked = desktop.matches
  menu.setAttribute('aria-expanded', desktop.matches)
  menu.addEventListener('click', () => setMenu(!root.classList.contains('sidebar-visible')))
  desktop.addEventListener('change', () => setMenu(desktop.matches))
  document.querySelector('.scrim').addEventListener('click', () => setMenu(false))
  document.addEventListener('keydown', event => {
    if (event.key !== 'Escape') return
    if (jump.open) {
      jump.open = false
      jump.querySelector('summary').focus()
    }
    if (!desktop.matches && root.classList.contains('sidebar-visible')) {
      setMenu(false)
      menu.focus()
    }
  })
  document.addEventListener('click', event => {
    if (!jump.contains(event.target) || event.target.closest('a')) jump.open = false
  })

  const search = document.querySelector('#mdbook-search-wrapper')
  if (search) {
    const toggle = document.querySelector('#mdbook-search-toggle')
    // The stock search bar scrolls to the top. Keep the reader's place under the overlay.
    let position
    const remember = () => { if (search.classList.contains('hidden')) position = scrollY }
    toggle.addEventListener('click', remember, true)
    document.addEventListener('keydown', event => {
      if (event.key === '/' || event.key === 's') remember()
    }, true)
    new MutationObserver(() => {
      if (position === undefined) return
      window.scrollTo(0, position)
      if (search.classList.contains('hidden')) position = undefined
    }).observe(search, { attributes: true, attributeFilter: ['class'] })
    search.addEventListener('click', event => {
      if (event.target === search || event.target.closest('button')) {
        toggle.dispatchEvent(new KeyboardEvent('keydown', { key: 'Escape', bubbles: true }))
        toggle.focus({ preventScroll: true })
      }
    })
  }

  const active = sidebar.querySelector('a.active')
  active?.setAttribute('aria-current', 'page')
  const eyebrow = document.querySelector('.eyebrow span')
  if (active) eyebrow.textContent = active.textContent.trim()
  const chapter = sidebar.querySelector('.chapter')
  if (chapter) {
    // mdBook renders part titles and chapters as siblings in SUMMARY.md order.
    let section
    for (const item of [...chapter.children]) {
      if (item.classList.contains('part-title')) {
        const button = document.createElement('button')
        button.textContent = item.textContent
        item.replaceChildren(button)
        const list = document.createElement('ol')
        item.append(list)
        section = list
        button.addEventListener('click', () => showSection(list, list.hidden))
      } else if (section && item.querySelector('a')) {
        section.append(item)
      }
    }

    function showSection(list, open) {
      list.hidden = !open
      list.previousElementSibling.setAttribute('aria-expanded', open)
    }

    for (const list of chapter.querySelectorAll('.part-title > ol')) {
      showSection(list, list.contains(active))
      if (!list.hidden) eyebrow.textContent = list.previousElementSibling.textContent
    }

    for (const toggle of chapter.querySelectorAll('.chapter-fold-toggle')) {
      const row = toggle.closest('li')
      row.classList.toggle('expanded', row.contains(active))
      toggle.setAttribute('role', 'button')
      toggle.setAttribute('aria-label', 'Toggle subsections')
      toggle.tabIndex = 0
      const update = () => toggle.setAttribute('aria-expanded', row.classList.contains('expanded'))
      update()
      toggle.addEventListener('click', update)
      toggle.addEventListener('keydown', event => {
        if (event.key === 'Enter' || event.key === ' ') {
          event.preventDefault()
          toggle.click()
        }
      })
    }
  }

  const overview = document.querySelector('#board-overview')
  if (overview) {
    document.querySelector('main img[src="images/rp2350-one.webp"]')?.closest('p')?.replaceWith(overview.content)
  }
  const board = document.querySelector('main [data-board]')
  if (board && location.protocol !== 'file:' && !navigator.connection?.saveData &&
      window.WebGL2RenderingContext && window.DecompressionStream && window.ResizeObserver &&
      window.IntersectionObserver && !printBook) {
    const module = new URL('images/boards/viewer.js', document.baseURI)
    import(module).catch(error => console.warn('Using still board renders', error))
  }

  document.addEventListener('DOMContentLoaded', () => {
    const headings = sidebar.querySelector('.on-this-page')
    if (headings) {
      const outline = document.querySelector('aside .outline')
      const wide = matchMedia('(min-width: 1141px)')
      function placeOutline() {
        jump.open = false
        jump.hidden = wide.matches
        outline.hidden = !wide.matches
        const host = wide.matches ? outline : jump.querySelector('.outline')
        host.append(headings)
      }
      placeOutline()
      wide.addEventListener('change', placeOutline)
    }
    const box = sidebar.querySelector('mdbook-sidebar-scrollbox')
    if (active && (active.offsetTop < box.scrollTop || active.offsetTop > box.scrollTop + box.clientHeight - 48)) {
      box.scrollTop = active.offsetTop - box.clientHeight / 3
    }
  })
})()
