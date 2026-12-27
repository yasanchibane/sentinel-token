// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

;(() => {
  const panel = document.querySelector('main [data-ci-plan]')
  if (!panel || document.body.classList.contains('print-book')) return

  // Use the code blocks from this version of the book, including for nested release URLs.
  const examples = {
    'run_keys.sh': ['', 'run-keys-sh'],
    'key_checks.py': ['sdk/pytest.html', 'key-checks-py'],
    'check_key.py': ['existing-tests.html', 'check-key-py'],
    'key_report.py': ['ci/reports.html', 'key-report-py'],
    'run_browser.sh': ['', 'run-browser-sh'],
    'site.py': ['first-key.html', 'site-py'],
    'site.html': ['first-key.html', 'site-html'],
    'screen.toml': ['verification.html', 'screen-toml'],
    'key.config.mjs': ['sdk/playwright.html', 'key-config-mjs'],
    'login.spec.mjs': ['sdk/playwright.html', 'login-spec-mjs'],
  }

  function code(page, id) {
    const source = page.getElementById(id)?.querySelector('pre code')?.textContent
    if (!source?.trim()) throw new Error('Missing example ' + id)
    return source.trimEnd() + '\n'
  }

  async function chapter(path) {
    const response = await fetch(path, { mode: 'same-origin' })
    if (!response.ok) throw new Error('Missing chapter ' + path)
    return new DOMParser().parseFromString(await response.text(), 'text/html')
  }

  // POSIX tar, regular files only. Names are fixed ASCII basenames from the lists above.
  function archive(files) {
    const encoder = new TextEncoder()
    const blocks = []
    for (const [name, text] of files) {
      const body = encoder.encode(text)
      const header = new Uint8Array(512)
      const write = (offset, value) => header.set(encoder.encode(value), offset)
      write(0, name)
      write(100, '0000600\0' + '0000000\0' + '0000000\0')
      write(124, body.length.toString(8).padStart(11, '0'))
      write(136, Math.floor(Date.now() / 1000).toString(8).padStart(11, '0'))
      write(148, '        0')
      write(257, 'ustar\0' + '00')
      const checksum = header.reduce((sum, byte) => sum + byte, 0)
      write(148, checksum.toString(8).padStart(6, '0') + '\0 ')
      blocks.push(header, body, new Uint8Array((512 - body.length % 512) % 512))
    }
    return new Blob([...blocks, new Uint8Array(1024)], { type: 'application/x-tar' })
  }

  async function download(control, name, files, extra = []) {
    const state = control.parentElement.querySelector('[role=status]')
    const selects = control.closest('.session').querySelectorAll('select')
    for (const select of selects) select.disabled = true
    control.disabled = true
    state.textContent = 'Preparing files…'
    try {
      const pages = new Map([['', document]])
      const entries = await Promise.all(files.map(async file => {
        const [path, id] = examples[file]
        if (!pages.has(path)) pages.set(path, chapter(path))
        return [file, code(await pages.get(path), id)]
      }))
      const link = document.createElement('a')
      link.href = URL.createObjectURL(archive([...entries, ...extra]))
      link.download = name + '.tar'
      link.click()
      setTimeout(() => URL.revokeObjectURL(link.href), 30000)
      state.textContent = 'Prepared ' + link.download
    } catch {
      state.textContent = 'Could not load every file. Save the examples from the linked sections below.'
    } finally {
      for (const select of selects) select.disabled = false
      control.disabled = false
    }
  }

  const services = {
    github: ['key.yml', 'Review the runner label. Save as .github/workflows/key.yml.'],
    gitlab: ['key.gitlab-ci.yml', 'Merge the job into .gitlab-ci.yml.'],
    jenkins: ['Jenkinsfile', 'Review the pipeline before adding it to your project.'],
  }
  panel.className = 'session emu-job'
  panel.innerHTML = `
    <div class="job-settings">
      <label>Runner<span class="job-select"><select name="runner">
        <option value="export">No USB driver</option>
        <option value="usb">Dedicated USB host</option>
      </select></span></label>
      <label>CI service<span class="job-select"><select name="service">
        <option value="github">GitHub Actions</option>
        <option value="gitlab">GitLab CI</option>
        <option value="jenkins">Jenkins</option>
      </select></span></label>
    </div>
    <div class="job-result" aria-live="polite">
      <strong></strong><p></p><samp></samp>
      <details><summary></summary><pre><code></code></pre></details>
    </div>
    <div class="session-footer">
      <div class="session-caption"><span></span><div role="status"></div></div>
      <button type="button" class="session-primary">Download files</button>
    </div>`

  const button = panel.querySelector('button')
  function configure() {
    const mode = panel.querySelector('[name=runner]').value
    const service = panel.querySelector('[name=service]').value
    const [filename, note] = services[service]
    const usb = mode === 'usb'
    const files = ['run_keys.sh', 'key_checks.py', 'key_report.py']
    if (usb) files.push('check_key.py')
    const template = code(document, service + '-job')
    const job = usb ? template : template.replaceAll('rskey-usb', 'rskey-export')
      .replace('bash run_keys.sh usb', 'bash run_keys.sh export')
    panel.querySelector('strong').textContent = usb ? 'Verify a FIDO sign-in' : 'Find a marker on both keys'
    panel.querySelector('p').textContent = usb
      ? 'Use the pytest plugin and fido2 on an isolated host. Run one job at a time. Both keys approve touches automatically.'
      : 'Install rsk-emu and the pytest plugin. Each key records one step without attaching to USB.'
    panel.querySelector('samp').textContent = 'bash run_keys.sh ' + mode
    panel.querySelector('summary').textContent = 'Preview ' + filename
    panel.querySelector('code').textContent = job
    panel.querySelector('.session-caption span').textContent = note
    panel.querySelector('[role=status]').textContent = ''
    button.textContent = 'Download ' + (files.length + 1) + ' files (.tar)'
    button.onclick = () => download(button, 'rskey-' + service + '-' + mode, files, [[filename, job]])
  }
  panel.addEventListener('change', configure)
  configure()

  const browser = document.querySelector('main [data-browser-files]')
  if (!browser) return
  const files = ['run_browser.sh', 'key_report.py', 'site.py', 'site.html',
    'key.config.mjs', 'login.spec.mjs', 'screen.toml']
  browser.className = 'session'
  browser.innerHTML = `<div class="session-footer">
    <div class="session-caption"><strong>Playwright with a display key</strong>
      Sample site, display profile, test and report checks.<div role="status"></div>
    </div>
    <button class="session-primary" type="button">Download 7 files (.tar)</button>
  </div>`
  const save = browser.querySelector('button')
  save.onclick = () => download(save, 'rskey-playwright', files)
})()
