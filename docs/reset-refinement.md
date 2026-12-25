<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Cross-reset refinement pilot

**RS-Key is not formally verified**. This phase-6 pilot checks
`SEC-FIDO-006`, `ResetNeverWeakensSurvivingState`, against the TLA+
reset machine, the FIDO reset order, the `rsk-fs` power-cut contract and
a board test.

Each result has a limit. The C→B step is bounded. An executable oracle
checks the flash composition without proving the storage backend
deductively. A hardware-in-the-loop (HIL) run witnesses only the cut
that occurred.

## The property

At every step of `authenticatorReset`, a surviving usable secret must
retain its owner's access controls. This applies on success, on abort
and after power loss. The registry tracks three clauses.

| ID | Clause | Surviving fact | Gate that must still exist |
|---|---|---|---|
| `SEC-FIDO-006A` | `ResetKeepsThePinGate` | owner credential + owner seed | `EF_PIN` |
| `SEC-FIDO-006B` | `ResetKeepsTheAlwaysUvGate` | owner credential + owner seed | `EF_ALWAYS_UV` |
| `SEC-FIDO-006C` | `ResetKeepsTheBackupSeal` | owner's pre-reset seed | `EF_BACKUP_SEALED` |

Removing the backup seal reopens the one-time seed-export window.
The last clause protects the owner's surviving seed. A new seed provisioned
after reboot belongs to the next identity.

## Evidence ladder

| Layer | Owner | What it establishes |
|---|---|---|
| Requirement | `assurance/properties.toml` | Stable IDs, statements, and the bounded evidence ceiling |
| TLA+ B | `formal/RSKeySecurityState.tla` | Arbitrary ordering within the secret and gate phases; abort, real power cut, boot-time seed provisioning, and all three clauses |
| Rust refinement | `crates/rsk-fido/src/reset_assurance.rs` | The concrete phase machine and abstraction of the persistent/volatile facts observed by the clauses |
| Kani | `crates/rsk-fido/src/reset_refinement_kani.rs` | Initialization and one-step induction across begin, every relevant delete, phase advances, abort, finish, reboot, and an unrelated FID |
| Power-cut fuzz | `fuzz/fuzz_targets/power_cut.rs` | The real `rsk_fido::reset::reset` over `SeqStorage`, with byte-granular cuts inside writes/erases, fresh caches, `Fs::scan`, `ensure_seed`, and a second boot |
| Real board | `tests/29_reset_power_cut.py` | The same owner seed/PIN/alwaysUv/resident-credential scenario with physical USB power removed while RESET is in flight |

The [coverage table](assurance-vector.md#property-and-crate-coverage)
derives Kani, fuzz and runtime coverage by property name. A runtime value
of one identifies a registered HIL harness. A passing board run needs
its own record.

## Concrete projection C→B

`ResetPersistentView` observes both seed records, one representative resident
credential, the PIN and alwaysUv gates, and the backup seal. The credential is
usable only while the **owner's** old seed is reachable. `ResetVolatileView`
observes only the RAM seed copy and live token; all other `FidoState` buffers are
irrelevant to this property.

The transition projection uses production's own `reset_phase(fid)` classifier.
That classifier delegates to the shipped `is_fido_seed_fid`, `is_fido_fid`, and
`is_fido_gate_fid` predicates, so the proof cannot silently acquire a second
hand-written gate list. Its phases match the implementation:

1. Retire volatile state.
2. Delete `FIDO_SEED_FIDS`.
3. Sweep non-gate FIDO secrets until enumeration completes.
4. Sweep gates until enumeration completes.
5. Provision the next identity epoch.

**Why step 3 checks the seed again.** Step 2 uses a fixed two-FID `for`
loop without enumeration. It cannot stop the wipe. Step 3 selects
`is_fido_fid && !is_fido_gate_fid`, which includes the seed FIDs. If the
medium refused a seed deletion, enumeration returns that FID again and
the wipe stops before step 4 (0x098B).

The projection therefore allows 2→3 unconditionally. A live seed blocks
3→4. An earlier projection guarded 2→3 instead, making the secret sweep
with a live seed unreachable. The four harnesses then passed even when
steps 3 and 4 were merged, reproducing the audit run-36 defect.

`well_formed` is the induction domain. It requires retired volatile state once a
reset is active, the phase order above, and all three relational clauses. Kani
proves that construction starts inside this domain and that every modeled
concrete step preserves it. Each harness has a satisfiable `kani::cover!`; the
ordinary unit tests also inject one early-gate mutant per clause and require its
exact property to fail.

This is a finite Boolean projection and a one-step induction proof, not an
unbounded proof of the `sweep` loop. Loop termination and truncated enumeration
remain production tests; byte-level atomicity is composed below.

## The `rsk-fs` composition and reboot seam

The projection treats one completed `force_delete` as a record transition. The
lower contract is the existing `rsk-fs::powercut` oracle and its Kani rules:
`delete_landed` allows the old record or a fully deleted record, never a value
gone behind surviving metadata. The `power_cut` target now feeds a separate
input class through the complete real FIDO reset on the same cuttable flash
stack rather than adding another fuzz target.

After a cut the target drops the dead store, rebuilds `SeqStorage` with fresh
caches over the surviving bytes, scans it, runs boot-time `ensure_seed`, and
checks the three clauses. It then boots and scans once more so a verdict cannot
depend on the recovery mount's cache. The fuzzer samples sequences and fault positions.

## Real-power HIL

> **Destructive hardware test.** Use a disposable board with the no-touch
> test image. The emulator does not run this test. Only the maintainer
> flashes and operates the hardware.

```sh
nix develop -c python tests/29_reset_power_cut.py
```

The script exports and seals the owner's seed, sets a PIN, enables
alwaysUv and creates a resident credential. It then starts RESET and
requests a physical cable pull. For a relay, use `RSK_POWER_CUT_CMD`
and adjust the cut point with `RSK_POWER_CUT_DELAY_MS`.

### Confirming that RESET started

A board that never received RESET can pass all post-reboot checks. The
test therefore requires a `PROCESSING` frame on the request's channel.
`rsk_usb::ctaphid` enters `run_with_keepalive` only after reassembling
the complete CBOR request. The first `CTAPHID_KEEPALIVE` follows one
`KEEPALIVE_MS` later. `STATUS_PROCESSING` confirms the handler ran that
long. No wire signal confirms that an erase took place.

Every open HID handle receives every input report. Filtering by channel
prevents an unrelated slow CBOR command's `PROCESSING` frames from
counting while RESET is still unread in the OUT buffer.

The test reports `INCONCLUSIVE` in three cases.

| Observation | Interpretation |
|---|---|
| The board answered before power disappeared | RESET finished or was refused. Outside the CTAP 2.1 §6.6 window, `0x30` arrives well before the first keepalive. |
| `STATUS_UPNEEDED` | The board was waiting for touch, before any flash write. |
| Power disappeared before the request was confirmed | Without a `PROCESSING` frame the test cannot establish when RESET began. Only this case calls for a later cut. |

### Timing the cut

**Wait for `CUT POWER NOW` before disconnecting.** On the board recorded
in `assurance/board/PLAT-FLASH-001.toml`, the first keepalive came at
100 ms and a complete reset took 487.2 ms. Across all measured runs,
the prompt appeared within 0.11 ms of the window opening. A 200–300 ms
reaction to that prompt falls inside the window. Cutting on Enter lands
near 0 ms and is indistinguishable from a request that never arrived.
The relay defaults to `2 * KEEPALIVE_MS`.

**Unobservable interval.** `reset()` starts at 0. During its first
`KEEPALIVE_MS`, including `request_rescrub` and the first tombstones, any
cut is `INCONCLUSIVE`. On a simulated board with a 1 ms grid, the last
`unconfirmed` result was at 100 ms and the first `torn` result at 101 ms.
USB and host latency extend this interval on hardware by an unmeasured
amount. The 200 ms default leaves 100 ms above the threshold.
PLAT-FLASH-001 cannot cover earlier cuts without an earlier signal.

### Reading the log

Each run appends one JSON-lines record per cut. A sweep consists of
multiple runs. The default log sits outside the checkout. Override it with
`RSK_POWER_CUT_LOG`. The append operation accepts existing files and
refuses symlinks.

- **Lower bound.** The last frame received.
- **Upper bounds.** Sender transfer failure and disappearance observed
  by the host. A `ctaphid` read-budget timeout provides no bound.
- **Handler activity.** The first `PROCESSING` keepalive confirms the
  device was in RESET. Each timing bound includes its error floor.

The `records` field describes the cut. The script writes it before `main`
checks the rebooted device, so even a failed run can have a `torn` entry.
Match `run_id` in the shared log to the transcript, where it also appears
beside `PASS`. Use the transcript's exit code for the run verdict.

The roadmap still requires a separately recorded, fresh real-board PASS.

## Verus / Creusot decision

The pilot keeps the existing verifiers. Three measurements informed that decision.

- a direct Kani run through the full `FidoState::reset()` was stopped after
  72.45 s without a verdict while CBMC expanded `zeroize` loops through at
  least 398 iterations; the unrelated crypto buffers dominated the formula;
- after projecting the two volatile facts the property actually observes, the
  parent harness solved in 0.52 s and the three clause harnesses in 0.45–0.48 s
  on Kani 0.67.0; all four covers were reachable;
- the byte-level and full-state links are exercised by the real reset unit tests
  and power-cut fuzz, where the complete storage and `FidoState` are affordable.

The projection makes this bounded check tractable. It leaves open whether
an unbounded loop or state size would limit the argument. Verus or Creusot
would add a third toolchain and still require an abstraction. Revisit
that choice only if an unbounded sweep or multi-step state space cannot
be reduced without losing a security-relevant fact.
