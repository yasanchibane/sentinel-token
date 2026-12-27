// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

(() => {
  const viewer = document.querySelector('.diagram-view')
  if (!viewer?.showModal || document.body.classList.contains('print-book')) return

  const frame = viewer.querySelector('.viewer-image')
  const title = viewer.querySelector('#viewer-title')
  const zoom = viewer.querySelector('.zoom')
  const previous = viewer.querySelector('.previous')
  const next = viewer.querySelector('.next')
  const photo = new Image()
  frame.append(photo)

  // A chapter can link to the same capture from a table and a screenshot.
  const images = new Map()
  let gallery
  let current
  function setZoom(enlarge, x = 0.5, y = 0.5) {
    const minWidth = photo.classList.contains('vector') ? 1120 : photo.naturalWidth
    photo.style.width = enlarge ? Math.max(minWidth, photo.width * 2) + 'px' : ''
    viewer.classList.toggle('zoomed', enlarge)
    zoom.setAttribute('aria-label', enlarge ? 'Zoom out' : 'Zoom in')
    frame.tabIndex = enlarge ? 0 : -1
    if (enlarge) {
      frame.scrollLeft = x * photo.width - frame.clientWidth / 2
      frame.scrollTop = y * photo.height - frame.clientHeight / 2
    } else {
      frame.scrollTo(0, 0)
    }
  }

  function show(index) {
    current = (index + gallery.length) % gallery.length
    const { image, link, heading } = gallery[current]
    const source = image?.closest('picture')?.querySelector('source[media="screen"]')
    const src = source?.srcset || image?.src || link.href
    const caption = image?.closest('details')?.querySelector('summary')?.textContent.trim()
    photo.alt = image?.alt || link.textContent.trim()
    title.textContent = caption || heading || photo.alt
    title.title = title.textContent
    setZoom(false)
    photo.classList.toggle('vector', src.endsWith('.svg') || src.startsWith('data:image/svg+xml'))
    photo.src = src
    zoom.setAttribute('aria-disabled', String(!photo.complete || !photo.naturalWidth))
  }

  // Match a system theme change while a picture is open.
  new MutationObserver(() => {
    if (viewer.open && gallery[current].image?.closest('picture')) show(current)
  }).observe(document.documentElement, { attributes: true, attributeFilter: ['class'] })

  function register(link, image, heading) {
    const key = image?.src || link.href
    if (image || !images.has(key)) images.set(key, { link, image, heading })
    link.setAttribute('aria-haspopup', 'dialog')
    link.addEventListener('click', event => {
      if (event.button || event.metaKey || event.ctrlKey || event.shiftKey || event.altKey) return
      event.preventDefault()
      // Interactive boards own their gestures. Their stills are available without WebGL.
      gallery = [...images.values()].filter(item => !item.link.closest('[data-board]:has(.turn-board)'))
      previous.hidden = next.hidden = gallery.length < 2
      show(gallery.indexOf(images.get(key)))
      viewer.showModal()
    })
  }

  let heading
  for (const element of document.querySelectorAll('main :is(h1, h2, h3, h4, img, a[href])')) {
    if (element.matches('h1, h2, h3, h4')) {
      heading = element.textContent.trim()
      continue
    }
    if (element.matches('a')) {
      if (!element.querySelector('img') && /\.(svg|png|jpe?g|webp|gif)$/i.test(element.pathname)) {
        register(element)
      }
      continue
    }
    if (element.closest('.img-wrapper, button')) continue
    const media = element.closest('picture') || element
    let link = media.closest('a')
    // Linked diagrams keep the standalone, system-themed SVG as their href.
    if (link && link.href !== element.src && link.href !== element.src.replace(/\.light\.svg$/, '.svg')) continue
    if (!link) {
      link = document.createElement('button')
      link.type = 'button'
      // Replace mdBook's checkbox and its duplicate image only when dialog is supported.
      const wrapper = media.closest('.checkbox-label') || media
      wrapper.replaceWith(link)
      link.append(media)
    }
    link.classList.add('diagram-link')
    register(link, element, heading)
  }

  viewer.querySelector('.close').addEventListener('click', () => viewer.close())
  viewer.addEventListener('click', event => {
    if (event.target === viewer) viewer.close()
  })
  previous.addEventListener('click', () => show(current - 1))
  next.addEventListener('click', () => show(current + 1))
  viewer.addEventListener('keydown', event => {
    event.stopPropagation()
    if (viewer.classList.contains('zoomed') || event.altKey || event.metaKey || event.ctrlKey) return
    if (event.key === 'ArrowLeft') show(current - 1)
    if (event.key === 'ArrowRight') show(current + 1)
  })
  // Keep the book's sidebar swipe gesture outside the viewer.
  for (const type of ['touchstart', 'touchmove']) {
    viewer.addEventListener(type, event => event.stopPropagation(), { passive: true })
  }
  photo.addEventListener('load', () => {
    photo.style.setProperty('--ratio', photo.naturalWidth / photo.naturalHeight)
    zoom.removeAttribute('aria-disabled')
  })
  zoom.addEventListener('click', () => {
    if (photo.complete && photo.naturalWidth) setZoom(!viewer.classList.contains('zoomed'))
  })
  photo.addEventListener('click', event => {
    setZoom(!viewer.classList.contains('zoomed'), event.offsetX / photo.width, event.offsetY / photo.height)
  })
})()
