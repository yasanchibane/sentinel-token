// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

;(() => {
  if (document.body.classList.contains('print-book')) return

  const paths = {
    terminal: 'M4 5l7 7-7 7M12 19h8',
    desktop: 'M4 3h16q2 0 2 2v10q0 2-2 2H4q-2 0-2-2V5q0-2 2-2M12 17v4M8 21h8',
    restart: 'M3 11a9 9 0 1 1 3 8M3 5v6h6',
    copy: 'M10 8h9q2 0 2 2v9q0 2-2 2h-9q-2 0-2-2v-9q0-2 2-2M4 15q-1 0-1-2V5q0-2 2-2h8q2 0 2 1',
    run: 'M20 5v10H4m5-5-5 5 5 5',
    check: 'M4 13l5 5L20 6',
    deny: 'M6 6l12 12M18 6 6 18',
    next: 'M4 12h16m-7-7 7 7-7 7',
    stop: 'M5 5h14v14H5Z',
    touch: 'M9 10V5a2 2 0 0 1 4 0v5l5 1q3 1 2 5l-1 5H9l-5-7q-1-3 2-2l3 2v-4',
  }

  function icon(name) {
    return `<svg width="20" height="20" viewBox="0 0 24 24" fill="none" stroke="currentColor"
      stroke-width="1.8" stroke-linecap="round" stroke-linejoin="round" aria-hidden="true">
      <path d="${paths[name]}"/></svg>`
  }

  function button(label, type, symbol, click) {
    const control = document.createElement('button')
    control.type = 'button'
    control.className = 'session-' + type
    if (symbol) control.innerHTML = icon(symbol)
    control.append(label)
    control.addEventListener('click', click)
    return control
  }

  function copyButton(command) {
    const control = button('', 'copy', 'copy', async () => {
      try {
        await navigator.clipboard.writeText(command)
        control.innerHTML = icon('check')
        control.setAttribute('aria-label', 'Command copied')
      } catch {
        const range = document.createRange()
        range.selectNodeContents(control.previousElementSibling)
        range.setStartAfter(control.previousElementSibling.firstChild)
        const selection = window.getSelection()
        selection.removeAllRanges()
        selection.addRange(range)
        control.setAttribute('aria-label', 'Command selected. Copy it with your keyboard.')
      }
      setTimeout(reset, 1800)
    })
    function reset() {
      control.innerHTML = icon('copy')
      control.setAttribute('aria-label', 'Copy ' + command)
    }
    reset()
    control.title = 'Copy command'
    return control
  }

  function words(parent, parts) {
    for (const word of parts) {
      if (parent.childNodes.length) parent.append(' ')
      const token = document.createElement('span')
      token.textContent = word
      parent.append(token)
    }
  }

  // Commands and selected JSON fields come from the Native button examples.
  // Never run a shell command or contact a local emulator from a book page.
  function entry(command, result) {
    const line = document.createElement('div')
    line.className = 'session-entry'
    const [verb, ...args] = command.split(' ')
    line.innerHTML = `<div><span aria-hidden="true">$ </span>rsk-emu <b>${verb}</b></div>`
    words(line.firstElementChild, args)
    line.append(copyButton('rsk-emu ' + command))
    const out = document.createElement('samp')
    out.textContent = result
    line.append(out)
    return line
  }

  function panel(box, label, content, reset) {
    box.classList.add('session')
    box.innerHTML = `
      <div class="session-bar">
        <span>${icon(box.dataset.session === 'desktop' ? 'desktop' : 'terminal')}${label}</span>
      </div>
      ${content}
      <div class="session-footer">
        <div class="session-caption" role="status" aria-atomic="true"></div>
        <div class="session-actions"></div>
      </div>`
    const bar = box.querySelector('.session-bar')
    bar.append(button('Restart', 'restart', 'restart', reset))
    return {
      bar,
      caption: box.querySelector('.session-caption'),
      actions: box.querySelector('.session-actions'),
    }
  }

  function ceremony(box) {
    const desktop = box.dataset.session === 'desktop'
    const { bar, caption, actions } = panel(box, desktop ? 'Focus demo' : 'Terminal demo', `
      <div class="session-scene">
        <div class="session-console"></div>
        <div class="session-art">
          <button type="button" class="session-board" aria-label="Press BOOT on the virtual key"></button>
          <span>RP2350-One</span>
        </div>
      </div>`, () => prompt(false))
    if (!desktop) bar.firstElementChild.insertAdjacentHTML('beforeend', '<small>Selected JSON fields</small>')
    const screen = box.querySelector('.session-console')
    const board = box.querySelector('.session-board')
    let signIn = false
    const launch = entry('start --name alice', '{"name":"alice","backend":"native"}')
    const status = entry('status alice', '{"ready":true,"usb":true}')
    const request = entry('prompt alice', '{"kind":"presence",\n "actions":["touch","deny"]}')

    function render(heading, detail, primary, secondary) {
      const focused = actions.contains(document.activeElement) || document.activeElement === board
      const title = document.createElement('strong')
      title.textContent = heading
      caption.replaceChildren(title, detail)
      actions.replaceChildren(primary)
      if (secondary) actions.append(secondary)
      if (focused) primary.focus({ preventScroll: true })
    }

    function show(title, info, rows, active = true) {
      if (desktop) {
        screen.innerHTML = `<div class="session-device">alice · Native</div>
          <strong>${title}</strong><p>${info}</p>
          ${!active ? '' : `<div class="session-rp">localhost · ${signIn ? 'GetAssertion' : 'MakeCredential'}</div>`}`
      } else {
        screen.replaceChildren(...rows)
      }
    }

    function prompt(login) {
      signIn = login
      const action = login ? 'Sign in' : 'Register'
      show('Confirm request', 'Check the site and operation before pressing BOOT.',
        login ? [status, request] : [launch, status, request])
      render(action + ' on localhost', desktop ? 'Answer the request in Focus.' : 'Choose a response to see its command.',
        button(desktop ? 'Press BOOT' : 'Touch', 'primary', 'touch', () => answer(true)),
        button('Deny', 'secondary', 'deny', () => answer(false)))
      board.disabled = false
    }

    function answer(yes) {
      const word = yes ? 'touch' : 'deny'
      const title = yes ? (signIn ? 'Signed in' : 'Passkey registered') : 'Request denied'
      const info = yes ? (signIn ? 'The site verified the signature.' : 'Alice can now sign in.')
        : signIn ? 'Alice is still signed out.' : 'The site did not save a passkey.'
      show(yes ? 'Confirmed' : 'Denied', yes ? 'The key answered the request.' : 'Operation denied (0x27).',
        [status, request, entry(word + ' alice', '{"waiting":false,"request":null}')])
      const signedIn = yes && signIn
      const next = signedIn
        ? button('Sign out', 'secondary', null, signOut)
        : button(yes ? 'Sign in' : 'Retry', 'primary', 'next', () => prompt(signIn || yes))
      const stop = button('Stop key', signedIn ? 'primary' : 'secondary', 'stop', finish)
      render(title, info, signedIn ? stop : next, signedIn ? next : stop)
      board.disabled = true
    }

    function signOut() {
      show('Ready for requests', 'The key still holds the passkey.', [status, entry('prompt alice', 'null')], false)
      render('Signed out', 'Try denying the next sign-in.',
        button('Sign in', 'primary', 'next', () => prompt(true)),
        button('Stop key', 'secondary', 'stop', finish))
    }

    function finish() {
      show('No active key', 'The temporary key has stopped.',
        [entry('stop alice', '{"state":"stopped","process":false}'), entry('list', '[]')], false)
      render('Key stopped', 'A new temporary key starts empty.',
        button('Start again', 'primary', 'restart', () => prompt(false)))
    }
    board.addEventListener('click', () => answer(true))
    prompt(false)
  }

  // Each line is a sample response to a specific command, including an idle poll.
  const firstKey = [
    ['start --name alice --export-only', '{"name":"alice","state":"exported"}',
      'Start a temporary key', 'The key will listen on this computer without attaching to USB.'],
    ['status alice', '{"listening":true,"host":false,"ready":false}',
      'Check the connection', 'The key is running. Can local apps see it?'],
    ['prompt alice', 'null',
      'Look for a request', 'The OS has not attached the key. Is anything waiting for a touch?'],
    ['step alice', '{"step":2}',
      'Add a marker', 'Nothing is waiting. Mark where your test would begin.'],
    ['events alice --after 0', '[{"seq":1,"event":"listening"},\n {"seq":2,"event":"step"}]',
      'Read the event log', 'Look for the marker with sequence number 2.'],
    ['events alice --after 2 --timeout 1', '[]',
      'Read past the marker', 'Ask for events after #2 with a one-second timeout.'],
    ['stop alice', '{"state":"stopped","process":false}',
      'Stop the key', 'No new events arrived. Stop this temporary session.'],
    ['list', '[]',
      'Check the running keys', 'Check that alice has left the list of keys.'],
  ]

  const recordSession = [
    ['start --name demo --export-only --record first', '{"name":"demo","state":"exported"}',
      'Record from launch', 'Start a temporary key. Save its events under first.'],
    ['step demo', '{"step":2}',
      'Mark the test boundary', 'The key is listening. Add a marker to the recording.'],
    ['stop demo', '{"state":"stopped","process":false}',
      'Finish the trace', 'The marker is event #2. Stop the key to finish writing the files.'],
    ['show-report first', '{"complete":true,"truncated":false,"omitted":0}',
      'Check for gaps', 'Read the saved report with the key stopped.'],
  ]

  const repeatSession = [
    ['reproduce first --export-only --check-only', '{"started":false,"steps":[{"event":"step"}]}',
      'Read the plan', 'Use the recording from the previous guide. Inspect it before starting a copy.'],
    ['reproduce first --export-only --name copy --record second', '{"name":"copy","state":"exported"}',
      'Start a fresh key', 'The plan expects one marker. Record the new run under second.'],
    ['step copy', '{"step":2}',
      'Repeat the action', 'The new key is running. Write the marker yourself.'],
    ['follow first --name copy --timeout 5', '{"matched":1}',
      'Match the marker', 'Ask the guide to find the step in the new session.'],
    ['stop copy', '{"state":"stopped","process":false}',
      'Finish the repeat', 'One marker matched. Close the recording before comparing.'],
    ['compare first second', '{"full_history":true,"different_events":0,"first_difference":null}',
      'Compare both runs', 'Check the recorded events for the first difference.'],
  ]

  const lessons = {
    practice: [firstKey, 'The list is empty. You can now repeat the steps on your computer.'],
    record: [recordSession, 'The report is complete with no missing events. Use first in the reproduction guide.'],
    repeat: [repeatSession, 'The marker matched and the events agree. Check the application separately for a real sign-in.'],
  }

  function practice(box) {
    const [lesson, conclusion] = lessons[box.dataset.session]
    const { bar, caption, actions } = panel(box, 'Practice terminal', `
      <div class="session-log" role="log" aria-label="Sample output, selected JSON fields" tabindex="0"></div>
      <form class="session-form">
        <label><span aria-hidden="true">$</span>
          <span class="session-field">
            <span class="session-preview" aria-hidden="true"></span>
            <textarea aria-label="Practice command" autocorrect="off" autocomplete="off" autocapitalize="off"
              spellcheck="false" rows="1" maxlength="100"></textarea>
          </span>
        </label>
        <button type="submit" class="session-primary">Run ${icon('run')}</button>
      </form>`, () => start(0))
    const log = box.querySelector('.session-log')
    const form = box.querySelector('form')
    const input = form.querySelector('textarea')
    const preview = form.querySelector('.session-preview')
    const counter = document.createElement('span')
    counter.className = 'session-counter'
    bar.firstElementChild.append(counter)
    let step = 0

    function fit() {
      if (form.hidden) return
      input.style.height = 'auto'
      input.style.height = input.scrollHeight + 'px'
    }

    function start(index) {
      step = index
      const current = lesson[step]
      const done = !current
      const returnFocus = actions.contains(document.activeElement)
      counter.textContent = done ? 'Complete' : (step + 1) + ' / ' + lesson.length
      if (!step) {
        log.replaceChildren(entry('list', '[]'))
        const intro = document.createElement('div')
        intro.className = 'session-welcome'
        intro.innerHTML = '<strong>No keys are running</strong>Run each command to see a sample reply. Only selected fields are shown.'
        log.append(intro)
      } else {
        log.querySelector('.session-welcome')?.remove()
        while (log.childElementCount > step + 1) log.lastChild.remove()
        if (log.childElementCount === step) log.append(entry(...lesson[step - 1]))
      }
      log.scrollTop = log.scrollHeight
      form.hidden = done
      const title = document.createElement('strong')
      title.textContent = done ? 'Session complete' : current[2]
      caption.replaceChildren(title, done ? conclusion : current[3])
      actions.replaceChildren()
      if (step) actions.append(button('Back', 'secondary', null, () => start(step - 1)))
      if (done) {
        actions.append(button('Repeat', 'primary', 'restart', () => start(0)))
        actions.lastElementChild.focus({ preventScroll: true })
      } else {
        input.value = 'rsk-emu ' + current[0]
        preview.replaceChildren()
        words(preview, input.value.split(' '))
        preview.hidden = false
        input.removeAttribute('aria-invalid')
        fit()
        if (returnFocus) form.querySelector('button').focus({ preventScroll: true })
      }
    }

    input.addEventListener('input', () => {
      preview.hidden = true
      fit()
    })
    input.addEventListener('keydown', event => {
      if (event.key === 'Enter' && !event.isComposing) {
        event.preventDefault()
        form.requestSubmit()
      }
    })
    form.addEventListener('submit', event => {
      event.preventDefault()
      if (form.hidden) return
      const expected = 'rsk-emu ' + lesson[step][0]
      if (input.value.trim().replace(/\s+/g, ' ') !== expected) {
        input.setAttribute('aria-invalid', 'true')
        caption.textContent = 'Unexpected command. This step expects ' + expected
        actions.replaceChildren(button('Restore command', 'secondary', null, () => {
          start(step)
          input.focus({ preventScroll: true })
        }))
        return
      }
      start(step + 1)
    })
    start(0)
    if (window.ResizeObserver) new ResizeObserver(fit).observe(log)
  }

  function preview(box) {
    const boards = [...box.querySelectorAll('figure')]
    const controls = document.createElement('div')
    controls.className = 'session-options'
    controls.setAttribute('role', 'group')
    controls.setAttribute('aria-label', 'Preview a desktop board')
    function select(index) {
      boards.forEach((board, i) => {
        board.hidden = index !== i
        controls.children[i].setAttribute('aria-pressed', String(index === i))
      })
    }
    for (const [i, name] of ['Button', 'Touchscreen'].entries()) {
      controls.append(button(name, 'option', null, () => select(i)))
    }
    box.prepend(controls)
    select(0)
  }

  const box = document.querySelector('main [data-session]')
  if (box && lessons[box.dataset.session]) practice(box)
  else if (box) ceremony(box)
  const focus = document.querySelector('main [data-focus-preview]')
  if (focus) preview(focus)
})()
