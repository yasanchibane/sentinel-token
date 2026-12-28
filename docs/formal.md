<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Formal model

**RS-Key is not formally verified.** Choose a model below, then check its [evidence](assurance-vector.md).
TLC explores a finite state space for each configuration. A safety result applies to the model, constants
and invariants in that configuration. A liveness result also depends on
the fairness assumptions. Check the [bounds](assurance-bounds.md) and
[platform assumptions](platform-assumptions.md) before applying a result
to a device.

## The nine modules

The [model directory](https://github.com/RS-Key/RS-Key/tree/main/formal)
maps each model to its inputs and implementation. The modules below cover
different state machines. Separate refinement and trace modules check
specific connections between them and the implementation.

| TLA+ module | Question it checks |
|---|---|
| `RSKeySecurityState` | Can a protected operation bypass authorization, use another transport's touch or reuse an invalidated grant? What survives a power cut during reset? |
| `RSKeyAppletSeams` | Which PIV, OpenPGP and OATH privileges survive a SELECT, a refused authentication or removal of an access code? |
| `RSKeyStore` | Can a torn delete orphan metadata or a failed read make the cache hide a committed record? |
| `RSKeyRetryLattice` | Which PIV and OpenPGP counters can be refilled, blocked or reset by a recovery credential? |
| `RSKeyAppletPolicies` | Are slot policies, algorithm changes, access codes, touch and OTP replay limits enforced? |
| `RSKeyAdminSurface` | Are disabled applets unreachable, and can the operator still recover access? |
| `RSKeyTrustedDisplay` | Does confirmation apply to the relying party shown, after the prompt appears? |
| `RSKeyBootHardening` | Can a stale copy escape the scrub pass, or a warm reset lose the soft lock? |
| `RSKeyTransport` | Can CTAPHID mix channels, skip a continuation or overrun the declared length? |

For example, the boot model makes `PowerOnClearsScratch2` explicit.
A TLC search cannot establish what a physical power cycle does to
`WATCHDOG.scratch2`. Follow `PLAT-RESET-001` in the platform register for
the required measurement.

<!-- transport-bounds -->

## Refinement pilots

The [token pilot](token-refinement.md) compares a projection of
`FidoState` with the abstract token machine. The [cross-reset pilot](reset-refinement.md)
uses the production FID classifier and a bounded proof of reset phases.
The [store pilot](store-refinement.md) covers the cache and metadata
rules. The [authorization slice](authorization-slice.md) identifies
the assumptions needed to connect these results.

## Trace validation

The replay modules consume recorded emulator events in order. A refused
step stops the trace at that position. The negative control must stop
for its intended reason. A successful replay covers the observed events
and the branches they exercise. A branch whose precondition never occurs
still needs a separate test or recording.

## Which image a claim is about

Check the [build matrix](assurance-matrix.md) for the applicable feature,
board and package. A `no-touch` build removes the physical-consent
decision. A result about that decision on the default build cannot
establish it on the diagnostic image.

## Which threat a claim is against

Start at a named threat such as [the hostile host's protocol access](threat-model.md#TM-HOST-GATES).
The property registry cites its `TM-` identifier. Each priority property
needs a link to a defence or an explicit explanation of the missing link.
The report from `scripts/checks/threat_gate.py` also lists defences
without a registered property.

## The checks of the checks

- A negative control switches on a defect and must violate its intended
  invariant or temporal property. An unrelated failure, timeout or tool
  error leaves the claim untested.
- `formal/scopes.txt` sets minimum domains. For example, a cross-channel
  defect needs at least two channels to appear.
- `formal/floors.txt` gives expected verdicts and lower bounds on the
  explored states. A smaller search can hide a disabled action.
- The runner checks the TLA+ source before exploration. A misplaced
  guard or an `UNCHANGED` clause can make an action unreachable.

## Co-refutation

A model mutant tests whether a property can detect a specific defect.
For a corresponding Rust change, `comutate.py` applies the recorded
patch in a temporary worktree and runs the named tests or proof.
A test must expose the intended defect. A compilation failure cannot
establish that result. Compare the [expected outcomes](assurance-vector.md#model-and-code-mutations)
with a measured run before citing them.

## The registry

Use the [evidence vector](assurance-vector.md) to follow a property to
its model, Rust owners, tests, Kani harnesses, recorded traces and board
observations. The registry status is derived from the model and harness
names. Check the dated evidence for actual results. An accepted risk
needs an explicit decision.

## Running it

From the repository root, enter `nix develop`. Use
`./formal/run-tlc.sh --tiers` to see the generated configurations.
Run `./formal/run-tlc.sh Shipped.cfg` for one search or select a
complete tier. See [Testing](testing.md#formal-claims--what-is-and-is-not-verified)
for the scope of the checks and [Reproducing the results](reproducing.md)
for the software-only commands.

To replace a tier record, capture one complete run. Keep its raw logs
in `formal/out` until recording finishes. In the same shell,
choose `safety` or `liveness` and run

```sh
cd formal
tier=safety
mkdir -p out
./run-tlc.sh "$tier" > "out/$tier.txt" &&
  python3 ../scripts/checks/run_count_gate.py --record "out/$tier.txt"
```

The logs identify the checkout at launch. After a rebase, the report shows
both the original ID and the equivalent revision in the current history.
The SHA-256 digest covers the prepared model inputs, including local edits.
Changing those inputs requires fresh records for both tiers.

### Parallel runs

From the repository root in `nix develop`, choose a new output directory
for each trial. The plan uses the last recorded times. Its estimate assumes
the searches keep the same speed when they share the machine.

```sh
python scripts/formal/parallel_tlc.py --plan --safety-shards 2
python scripts/formal/parallel_tlc.py --output target/tlc-trial --safety-shards 2
```

The runner starts one, two or three safety processes and one liveness
process. It uses four workers per JVM if the machine can spare four slots
per concurrent JVM plus two extra, with at least ten slots in total.
Each slot needs one CPU and 2 GiB of memory within the cgroup limits.
Smaller hosts use two workers per JVM. Set `--workers 2`, `--workers 4` or
`--workers 6` to pin the count. The plan reports this choice and keeps
the original timings for the estimate.

With the usual heap limits, two safety processes and liveness can use
20 GiB of Java heap in total. Three plus liveness can use 24 GiB.
Leave room for the rest of the JVMs, the OS and the state files on disk.
Use `--defer-liveness` to run liveness after safety or use the sequential
commands above. Keep the checkout and toolchain unchanged during a trial.

Each process has its own output, state files and log. If a process fails,
the runner stops its peers and keeps the logs. On success, review
`target/tlc-trial/report.md` for elapsed time including validation,
individual process times and the sum of configuration times. Keep
`session.json` and the logs together. The session records the original
schedule even after the recorded times change.

To replace both tiers, run the following command before changing commits.
It checks the session and logs again, rebuilds the record and verifies it
before replacing `formal/runs.toml`. A partial run cannot be recorded.

```sh
python scripts/formal/parallel_tlc.py --record target/tlc-trial
```

## Recorded runs

The [run records](https://github.com/RS-Key/RS-Key/blob/main/formal/runs.toml)
retain the runner output and TLC summaries for each tier. To check the
inputs and print the table from a checkout, run
`python scripts/checks/run_count_gate.py --report` in the development shell.
A failed check stops the book build.

<!-- tlc-results -->

CI runs the safety tier on the schedule and path filters in
[`deep-checks.yml`](https://github.com/RS-Key/RS-Key/blob/main/.github/workflows/deep-checks.yml).
Run liveness locally with the heap settings in `formal/floors.txt`.
