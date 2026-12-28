<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Run your own tests in CI

Run the same test on Native and Picoem. Check the event log without
USB or verify a sign-in on a dedicated USB host.

<div data-ci-plan></div>

Have a test command already? [Wrap it with a temporary key](#a-reusable-shell-step).
For a web application, [test a refusal and a retry in Playwright](#collect-a-browser-run-in-ci).
For a quick check with Python alone, [run check_emu.py](cli/first-key.md#check-the-emulator-in-ci).

## Choose a runner

| What the runner has | What you can check | First command |
| --- | --- | --- |
| `rsk-emu` and the [pytest plugin](sdk/pytest.md#install-the-plugin), no USB driver | Launch both engines and receive a device event from each | `bash run_keys.sh export` |
| The same tools on a dedicated USB host with `fido2` | Register a credential, sign in and verify the signature on each engine | `bash run_keys.sh usb` |
| A browser on that host | Decline a login, check the account and sign in again | [Playwright with a USB key](sdk/playwright.md) |
| A separate guest that owns the USB controller | Exercise the client's own OS and driver stack | [Attach from the guest](external-usb.md), wait for its HID path or reader and run the test there |

Install [the executable](overview.md#start-here) with both backends
and [the pytest plugin](sdk/pytest.md#install-the-plugin) on the runner.
The export test covers the control connection. Only the USB test opens
the HID device from your application.

Give an automatic key a dedicated runner with no unrelated apps, personal
accounts or other authenticators. Run one USB job at a time there. A fresh
`RSK_EMU_HOME` separates libraries. Processes on the same host can still see
the attached USB device. Use trusted code and a fresh workspace for every
job. Exclude `runs/` from source control and workspace caches.

Check the runner from a shell under the job account. These examples
use Bash on Linux or macOS and a Python environment with `python` on PATH.

```sh
rsk-emu --version
python -m pytest --help | grep rskey-backend
```

An empty second result means the plugin did not load. Check the
[Python environment](sdk/pytest.md#install-the-plugin). For the USB job,
[check local attachment](connections.md#test-usb-before-starting-a-key)
and run `python -m pip install 'fido2>=2,<3'` in that environment.

[![A job starts a temporary key, runs the client, stops the key and keeps diagnostics for that attempt](../images/emulator/jobs.svg)](../images/emulator/jobs.svg)

## A reusable shell step

Save the following as `with_key.sh` in your project. It starts a
temporary Native key named `trial` with automatic presence, records the
session and stops the key when the command exits. Try the small
[GetInfo client](integrations.md#get-info-py) first, then substitute your own
command. The wrapper itself needs only Bash and `rsk-emu`.

<a href="#with-key-sh" data-example="with-key-sh">with_key.sh</a>

<div id="with-key-sh">

```bash
# Wrap one application command on a dedicated USB runner.
set -eu
umask 077
test "$#" -gt 0
mkdir -p runs
work=$(mktemp -d "$PWD/runs/client.XXXXXX")
export RSK_EMU_HOME="$work/keys"
echo "Private output: runs/${work##*/}"
cleanup() {
  result=$?
  trap - EXIT INT TERM
  if ! rsk-emu stop trial >"$work/stop.json"; then
    echo "Check key cleanup before reusing this host" >&2
    if [ "$result" = 0 ]; then result=1; fi
  fi
  exit "$result"
}
trap cleanup EXIT
trap 'exit 130' INT
trap 'exit 143' TERM
rsk-emu start --name trial --auto --record "$work/record" >"$work/start.json"
"$@"
```

</div>

```sh
python -m pip install 'fido2>=2,<3'
bash with_key.sh python get_info.py trial
bash with_key.sh cargo test
```

The first client opens the HID path from `rsk-emu status trial`. Expect
a list of FIDO versions and the Client PIN setting. For a card test add
`--wait-pcsc` to the start line and use [the reported reader](integrations.md).

Test the failure path once with `bash with_key.sh bash -c 'exit 37'`.
Check `echo $?` immediately in your interactive shell. It should print
`37`. Under the printed directory check `stop.json` and
`record/SESSION/trace.zip`. The exact recording directory is in
`start.json` under `record`. Cleanup failure turns a successful command
into a failure and preserves a failing command's exit code.

A forced shutdown can prevent the trap from running. Before recycling
that worker, use its original `RSK_EMU_HOME` (the `keys` subdirectory)
to [check for a surviving owner](recovery.md). Keep the directory
private until you have finished investigating.

## Run both backends

Put these files in an empty project directory. Each filename leads to
a downloadable example. The export job needs three files. Add
`check_key.py` for USB.

| File | Purpose |
| --- | --- |
| [run_keys.sh](#run-keys-sh) | Select the case and collect a new run directory |
| [key_checks.py](sdk/pytest.md#key-checks-py) | Define the event and login tests |
| [check_key.py](existing-tests.md#check-key-py) | Speak CTAP through the selected HID path for `usb` |
| [key_report.py](ci/reports.md#key-report-py) | Read JUnit and verify that both recordings belong to the run |

Save <a href="#run-keys-sh" data-example="run-keys-sh">run_keys.sh</a> beside the Python files, then run it from Bash.

<details id="run-keys-sh">
<summary><code>run_keys.sh</code> — run one pytest case on both backends and check the recordings</summary>

```bash
# Run from the project root in a fresh, private CI workspace.
set -eu
umask 077
case "${1:-}" in
  export) test_id=test_marker; mode=--rskey-export-only ;;
  usb)    test_id=test_login;  mode=--rskey-auto ;;
  *) echo "Usage: bash run_keys.sh export|usb" >&2; exit 2 ;;
esac
mkdir -p runs
work=$(mktemp -d "$PWD/runs/key.XXXXXX")
export RSK_EMU_HOME="$work/keys"
echo "Private output: runs/${work##*/}"
rc=0
python -m pytest -q "key_checks.py::$test_id" "$mode" \
  --rskey-backend both --rskey-trace on --rskey-artifacts "$work/artifacts" \
  --junitxml="$work/result.xml" >"$work/pytest.log" 2>&1 || rc=$?

summary() {
  python key_report.py counts "$work/result.xml" >"$work/counts.tmp" &&
    mv "$work/counts.tmp" "$work/counts.json" &&
    cat "$work/counts.json"
}
if ! summary 2>"$work/summary.log"; then
  echo "No readable JUnit totals. Check summary.log and pytest.log." >&2
  if [ "$rc" = 0 ]; then exit 1; fi
fi
if [ "$rc" != 0 ]; then
  echo "pytest exited $rc. Check pytest.log." >&2
  exit "$rc"
fi
if ! python key_report.py pair "$work/result.xml" >/dev/null 2>"$work/pair.log"; then
  echo "Expected a clean recording from each backend. Check pair.log." >&2
  exit 1
fi
```

</details>

Run `bash run_keys.sh export` locally. On a provisioned USB runner
install `fido2` as above and run `bash run_keys.sh usb`. Each command
prints its own directory followed by the JUnit totals.

```text
Private output: runs/key.exo0Te
{"tests": 2, "failures": 0, "errors": 0, "skipped": 0}
```

### Diagnose the job

A job can fail with zero failed tests. Check how many ran and whether
both have a complete recording. Try each case in a fresh directory.

<div data-cases="Try a job outcome">

| Run | Command | Result | Where to look |
| --- | --- | --- | --- |
| Both engines | `bash run_keys.sh export` | Exit 0 · 2 passed | `counts.json` has two tests. The pair check matched one session per backend. |
| One engine | `PYTEST_ADDOPTS="-k native" bash run_keys.sh export` | Exit 1 · 1 passed | pytest passed. `pair.log` says `Expected two clean tests`. Restore the second backend. |
| No matching test | `PYTEST_ADDOPTS="-k missing_case" bash run_keys.sh export` | Exit 5 · 0 selected | Check the selection in `pytest.log`. The wrapper preserves pytest’s exit code. |

</div>

For a fixture error, read `pytest.log` first. If `counts.json` is
missing, inspect `summary.log` and the XML on that worker. Keep the
[original results and traces](ci/reports.md) private. If you change
the test matrix, change the expected pair in `key_report.py` too.

## Job fragments

The examples below use USB. For the files from the job picker,
extract the archive in an empty directory. Review the job file and
adjust the runner label before adding it to your project. Run the Bash
command there first. Start every CI job with an empty `runs/`. The examples keep
only `counts.json` in the CI artifact store, even on failure when JUnit
is available. A missing summary indicates a collection problem. Keep the
job exit code as the verdict. For private investigation, read the
[original reports](ci/reports.md) on the runner before workspace cleanup.

For example, to try the GitHub Actions export job locally, start in
the empty directory containing the downloaded archive.

```sh
tar -xf rskey-github-export.tar
bash run_keys.sh export
```

Keep the three scripts in the project root. Add `runs/` to `.gitignore`.
Review `key.yml` before placing it in the workflow directory.

### GitHub Actions

Save `key.yml` as `.github/workflows/key.yml`. Replace `rskey-usb`
with the label of your dedicated Linux runner. Start the job manually
from a trusted revision.

<div id="github-job">

```yaml
name: RS-Key tests
on: workflow_dispatch
permissions:
  contents: read
jobs:
  key-tests:
    runs-on: [self-hosted, linux, rskey-usb]
    timeout-minutes: 20
    steps:
      - uses: actions/checkout@3d3c42e5aac5ba805825da76410c181273ba90b1 # v7.0.1
      - id: keys
        run: bash run_keys.sh usb
      - if: always() && steps.keys.outcome != 'skipped'
        uses: actions/upload-artifact@cf430e030ddbb5b0abf93d22962f4752f3646cd9 # v7.0.2
        with:
          name: key-counts
          path: runs/key.*/counts.json
          if-no-files-found: error
          retention-days: 3
```

</div>

### GitLab CI

Add this job to `.gitlab-ci.yml`. Reserve the `rskey-usb` tag for compatible
runners. The resource group serializes this project's jobs using that group.

<div id="gitlab-job">

```yaml
key-tests:
  tags: [rskey-usb]
  resource_group: rskey-usb
  script:
    - bash run_keys.sh usb
  artifacts:
    when: always
    expire_in: 3 days
    paths:
      - runs/key.*/counts.json
```

</div>

### Jenkins

Use a single-executor USB agent with a fresh workspace. This scripted
pipeline still reaches the archive step when the shell exits nonzero.

<div id="jenkins-job">

```groovy
node('rskey-usb') {
    checkout scm
    try {
        sh 'bash run_keys.sh usb'
    } finally {
        archiveArtifacts artifacts: 'runs/key.*/counts.json', allowEmptyArchive: true
    }
}
```

</div>

For a worker without USB, use its own label (for example
`rskey-export`) and run `bash run_keys.sh export`. The same [report checks](ci/reports.md)
apply. For browser coverage, add the following step on the USB host after
the two pytest fixtures have closed.

## Collect a browser run in CI

<div data-browser-files></div>

Install the [Playwright dependencies](sdk/playwright.md#set-up-the-project)
and Chromium on the dedicated USB host. Put `run_browser.sh` and
[key_report.py](ci/reports.md#key-report-py) beside the [site files](first-key.md#start-the-sample-site),
[config and spec](sdk/playwright.md#set-up-the-project) and the disposable
[screen.toml](verification.md#verify-on-the-display). Leave port 8765 free.
Run `bash run_browser.sh` in a fresh workspace.
The same command fits a GitHub `run` step, a GitLab `script` entry or a
Jenkins `sh` step.

<a href="#run-browser-sh" data-example="run-browser-sh">run_browser.sh</a>

<div id="run-browser-sh">

```bash
set -eu
umask 077
mkdir -p runs
mkdir runs/browser
export RSK_EMU_HOME="$PWD/runs/browser/keys"
rc=0
RSK_UV=1 npx playwright test --config=key.config.mjs \
  >runs/browser/playwright.log 2>&1 || rc=$?
python key_report.py playwright runs/display/results.json \
  >runs/browser/attempts.log 2>&1 || {
    if [ "$rc" = 0 ]; then exit 1; fi
  }
exit "$rc"
```

</div>

Read `runs/browser/playwright.log` for the test verdict and
`runs/browser/attempts.log` for the [session check](ci/reports.md#from-playwright-json).
The script preserves the runner's failure even if the browser could
not start and no key trace exists. A passing test with a missing or
mismatched recording also fails this step. The script creates
`runs/browser` once to avoid mixing logs across jobs.

Keep `runs/display/html` and `runs/display/results` private. The
`counts.json` in the earlier job describes pytest alone. A passing
pytest summary can accompany a failed browser step.
