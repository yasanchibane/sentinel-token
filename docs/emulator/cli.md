<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# The emulator CLI

Start a virtual USB key with `rsk-emu`. When your app asks for a touch,
inspect the request in your terminal. Try approving it or denying it.

<div data-session="cli">

On the [sample site](first-key.md#start-the-sample-site), choose **Register**.
Inspect the prompt with `rsk-emu prompt alice`. The Native button key
offers `touch` and `deny`. Try both on separate requests.

</div>

[Try your first commands without a USB driver](cli/first-key.md) or
[repeat the registration in your browser](control.md#answer-a-browser-request).

## Connect your application

[Install the emulator](overview.md#start-here) and the USB/IP client for
your system. In one terminal, start a temporary key. Use a test account
and disconnect other authenticators for this exercise.

```sh
rsk-emu start --name alice
rsk-emu status alice
```

Wait for `ready` to be `true`. For FIDO, check `hid`. For smart cards,
[start with `--wait-pcsc`](integrations.md#select-piv-with-pcsc) and check
`reader`. Your application uses that device through the operating system.

In a second terminal, run [your usual test command](existing-tests.md).
When it needs a touch, inspect the request from the first terminal.

```sh
rsk-emu prompt alice
```

If the prompt lists `touch` and you recognize the request, run
`rsk-emu touch alice`. Check the result in your application.
A response from the key can still fail verification on the server.

When you finish, run `rsk-emu stop alice`. The temporary key loses its
credentials. For repeat runs, [save a key and take a snapshot](snapshots.md)
before the test.

## Put it in a test

[Choose a job for GitHub Actions, GitLab CI or Jenkins](ci.md).
Run the same command locally before scheduling it.

- **No USB driver on the runner?** [Check the emulator and its event log](cli/first-key.md#check-the-emulator-in-ci)
  with Python 3 and `rsk-emu`.
- **Run a command in CI.** [Save the shell wrapper](ci.md#a-reusable-shell-step)
  and run `bash with_key.sh cargo test` on a dedicated USB runner. It
  starts a key, records the run and stops the key even if the test fails.
- **Decide which prompt to approve.** [Bind your answer to the request](control.md#bind-the-answer-to-the-prompt-you-inspected)
  or use [Python or TypeScript](sdk.md) to wait for a particular action.
- **Investigate a failure.** [Record a session](recordings.md), find the
  request and [repeat it from the same state](reproduction.md).

For flags and exit codes, see the [CLI reference](reference/cli.md).
To operate the same key with the mouse, [open the desktop](desktop.md).
