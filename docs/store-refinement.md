<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Store refinement pilot

**RS-Key is not formally verified**. This third and smallest C→B pilot
connects the `present` and `decided` cache variables in `RSKeyStore` to
the `Fs` primitives that update them. Kani checks individual cache steps.
A [separate host sweep](#the-persistent-half-exhaustively-on-the-host)
checks persistent records over bounded sequences.

Storage v2 adds authenticated authority, automatic boot migration and
authenticated recovery below the cache. The model assumes the backend
append contract. Native and real-NOR fuzz tests exercise the MAC
construction, replicated journal, import and root transition. The pilot
does not prove those mechanisms.

## Why only half

Five of `RSKeyStore`'s seven variables describe persistent state. They are
`val`, `meta`, `dead`, `metaAbsent` and the FID map they range over.
The model derives from the four `*_landed` predicates in
`crates/rsk-fs/src/powercut.rs`. The `powercut_kani.rs` harnesses prove
them and the `power_cut` fuzz target checks them against a real medium.

The remaining variables, `present` and `decided`, live in RAM and are
private to `fs.rs`. Power-cut checks cannot observe them and other crates
cannot test them directly. Audit run-36 found a shipped bug in this gap.
A failed read could cache a record as absent.

## What the harnesses claim

Six harnesses in `crates/rsk-fs/src/store_refinement_kani.rs` name the
corresponding model actions. The projection in `store_assurance.rs` reads
the production bitmaps and calls the production primitives. It uses
a `#[path]` child of `fs.rs` to keep those methods private.

| Model action | Concrete step | The clause |
|---|---|---|
| `Put(f, v)` | `mark_present` | `f` is decided live; no other FID moves |
| `Delete(f)` | `mark_absent` | `f` is decided absent; a live neighbour stays live |
| `Confirm(f)`, `fault = FALSE` | `record_unless_faulted` | the backend's answer is cached as decided |
| `Confirm(f)`, `fault = TRUE` | `record_unless_faulted` | **nothing** is cached — audit run-36 |
| `Init` / `Reboot` | `Fs::new` | nothing cached, nothing decided |
| — | `known_absent` | a clear present bit is trusted only once decided confirms it |

Two more harnesses in `store_meta_kani.rs` check
[EF_META read failures](#metadata-read-failures).

**Why two symbolic FIDs?** In `[present EXCEPT ![f] = …]`, only one
element changes. The implementation uses `fid >> 3` and `1 << (fid & 7)`
to select a bit. A wrong shift could alias two files. Calling `mark_absent`
on one would then mark the other absent, violating `NoFalseAbsent`.
A single-FID harness cannot detect this.

## The scope, and what it cost

### Bitmap size and runtime

Production uses one bit per FID over `0x0000..=0xFFFF`, or 8 KiB. Under
`cfg(kani)`, `FID_PRESENT_BYTES` is 3. This is the smallest chosen domain
with both within-byte and cross-byte neighbors. The harnesses derive the
domain from `store_assurance::FID_LIMIT`.

| Bitmap | Measured runtime |
|---|---|
| Full width | Writing harnesses took 149 s, 273 s, 302 s, 520 s and 794 s. |
| Three bytes | Each of the six harnesses took 0.04–0.08 s. The entire `rsk-fs` set took under ten seconds. |

Two full-width runs exceeded the 5-minute FAST limit in
`scripts/testing/kani.sh`. The policy would move the crate to SLOW,
including the four 0.5-second `powercut` rules.

The reduced proof covers only the FIDs it enumerates. A compile-time
assertion now checks the full production width so every FID fits the map.

```rust
#[cfg(not(kani))]
const _: () = assert!(((u16::MAX >> 3) as usize) < FID_PRESENT_BYTES);
```

### Metadata alias

In the reduced map, `EF_META` uses `0x0017`, bit 23 of 24. This places
the metadata blob inside the symbolic FID domain. Three differences
from production matter.

- **Bounds.** In production, `fid >> 3` maps `0xE010` to byte 7170 of
  8192. The compile-time assertion covers this.
- **Collisions.** `0xE010` lies outside all applet ranges. The alias
  `0x0017` allows an otherwise impossible `meta_add` on EF_META itself.
  `store_meta_kani.rs` explicitly assumes this collision away.
- **Enumeration.** The `fid == EF_META` skip in `scan` (`fs.rs:287`)
  also compiles under `cfg(kani)`, excluding FID 23 from a domain the
  harnesses can draw from. No current harness calls `scan`. A future
  `Scan` proof would need to account for the difference.

`VIEW_FIDS` starts at `0x0301`, outside the 24-bit map. Only `cfg(test)`
reads it. The original seven-alternative measurement, including the triple
"around `EF_META`", used `0xE010` and remains applicable.

## What this is not

`NoOrphanedMetadata`, `NoRecordLostToMetaWrite`, `NoFalseMetaAbsent`
and `NoSilentOrphan` remain `MODELLED-ONLY`. Their implementation evidence
comes from the host sweep in `store_steps_tests.rs`. The `assurance_gate`
check derives `BOUNDED` from Kani harness names.

### Metadata read failures

Before aliasing, a harness calling only `meta_add` failed on the presence map.

  ```console
  ** 1 of 164 failed (34 unreachable)
  Failed Checks: index out of bounds: the length is less than or equal to the given index
   File: "crates/rsk-fs/src/fs.rs", line 140, in fs::Fs::<…>::decided_bit
  Verification Time: 0.110 s
  ```

The failure came from the value of `EF_META` (`0xE010`, index 7170).
The same one-line alias technique used for `FID_PRESENT_BYTES` allowed
metadata paths to run under `cfg(kani)`. Changing only
`#[cfg(kani)] EF_META = 0x0017` gave `0 of 164 failed`, `SUCCESSFUL`
in 0.223 s.

The `pr` tier measured two fault-site checks in `store_meta_kani.rs`
using the cache harnesses' `FaultBackend`.

- `meta_add` refuses a failed EF_META read instead of rebuilding from an
  empty blob (0.317 s). `BugMetaAddDropsOnFault` fails on the faulted path.
- `meta_delete` never caches the failed read as a decided absence (0.156 s).
  `BugMetaDeleteDropsOnFault` fails on the faulted path.

Each harness asserts both directions separately. Otherwise a `meta_add`
that always refused would pass. Kani 0.67 prints "a placeholder message"
for each `assert!` here. The failing line distinguishes the intended
failure from its inverse.

**Status.** `SEC-STORE-003` and `SEC-STORE-004` stay `MODELLED-ONLY`.
The two harnesses deliberately omit the property names.
`assurance_gate` FORCES `BOUNDED` from a harness function name containing
the property's name, regardless of domain, bound or `cfg`. The
`FaultBackend` has no blob and cannot represent `meta[f]`. These harnesses
check the guard at the fault site on a reduced domain. They cannot
establish that no record was lost. `BOUNDED` there
  would be a scalar going up while the domain went quietly down.
Extending the `present`/`decided` arithmetic to the whole shipped `u16`
domain would require a theorem that has no owner.

**Medium-backed checks.** With the alias, a single-blob backend and
`META_MAX` reduced from 1024 to 32, both obligations timed out at 420 s
(`CBMC timed out`). The solver spent 419.9 s on record preservation
during `meta_add` and 420.7 s on reporting a live blob as absent. Blob
reconstruction accounts for that cost. The host sweep covers these cases.

### Other proof limits

- **`Scan`.** Truncated enumeration requires a backend that can stop early.
  `fs_tests.rs` covers this outside Kani.
- **Sequences.** Kani checks one step at each FID in its domain.
  `SEC-STORE-002` is `BOUNDED`. The host sweep limits sequence length.
- **Per-FID projections.** Rust predicates for individual model steps
  matched the corresponding `*_landed` functions in `powercut.rs` with
  0 disagreements over a five-valued domain. Both sides computed the same
  Boolean function, so the comparison supplied no independent evidence.

Two properties need step recorders. A file can legally hold metadata
without a value, so the violation depends on whether the record survived
a delete. The third spans FIDs because `meta_add` could drop another
file's record. See phase 7 in `git show ce808ca9:formal/README.md`.

## The persistent half, exhaustively on the host

`store_steps_tests.rs` drives the production `Fs` on a real medium with
three FIDs. After each step it reads the applicable recorders, five in
total across four properties. `NoRecordLostToMetaWrite` requires two
neighbors to distinguish a rewrite preserving every other file from one
preserving only the file under observation.

| Sweep | What it covers | Size |
|---|---|---|
| every three-step sequence | the clauses over a fresh store | 12³ = 1728 orderings, 5184 steps |
| the same, then a reboot with no `scan` | EF_META UNKNOWN rather than confirmed — the 0x077C door | 1728 × 12 more steps |
| every two-step sequence over a failing medium | the FAULT path three of the recorders are about | 144 orderings |
| each of the three helper predicates against the state its invariant forbids | that a recorder can answer TRUE at all, and one state over that it does not | 3 × 2 assertions |
| the fifth recorder | pairs a predicate with what `Fs::delete` ANSWERED, which no `StoreView` carries — so the sweeps above are where it is read | — |
| a live-read counter per recorder | that the sweeps are not a loop over nothing | 5 counters, each `> 0` in the sweeps that reach it |

### What the sweep detects

Applying `BugDeleteMetaOnlyUnderPresent` from `comutants.toml` to `fs.rs`
reproduces the 0x077C defect in 0.00 s.

```console
NoOrphanedMetadata: [MetaAdd(0)] then Delete(0) left a record over a gone value
```

Deleting a metadata-only file is the shortest witness. All three
recorders have one now — `BugMetaAddDropsOnFault` gives `NoRecordLostToMetaWrite:
[] then MetaAdd(0) dropped a bystander's record` and `BugMetaDeleteDropsOnFault`
gives `NoFalseMetaAbsent: [] then MetaDelete(0) cached absence over a live
record`. The first of those survived the first sweep, because
the faulting medium failed writes as well as reads. `NoRecordLostToMetaWrite`
requires a failed read followed by a successful rewrite.

The sweep also counts opportunities to observe a failure. Making `put`
and `meta_add` inert once let ~26 000 ineffective steps pass. The check now
reports `NoOrphanedMetadata was never read from a state it could refuse`.

### Which test checks write order?

`BugDeleteValueBeforeMeta` reverses the two backend writes and survives
the sweep. The final states can differ even without a power cut. With
a bystander record and a failed `remove`, `Put(0), MetaAdd(0),
MetaAdd(1), Delete(0)` leaves `meta=[false,true,false]` in production and
`meta=[true,true,false]` with the writes reversed. Both retain `val[0]`,
so neither violates `NoOrphanedMetadata`.

The `delete_landed` predicate in `powercut.rs` checks ordering.
`cargo test -p rsk-fs` catches the mutation through
`powercut::tests::a_cut_never_leaves_metadata_behind_a_file_that_is_gone`.

### The one shape the sweep could not judge, and the defect behind it

The model originally covered medium faults in `MetaAdd` and `MetaDelete`
only. The `dead` flag in `Delete` represented a power cut. The sweep
therefore had no rule for evaluating `NoOrphanedMetadata` after a
faulted `Delete` and injected faults only into the two modeled operations.

**Observed defect.** `Fs::delete` discarded the `meta_delete` error
with `let _ =` in `fs.rs`, then removed the value. When one EF_META read
failed and later reads succeeded, deleting a file containing data returned
`Ok(())` and left its metadata behind.

```console
delete returned : Ok(())
after: meta=[true, false, false]  val=[false, false, false]
```

This reproduced the 0x077C end state without a power cut or a metadata-only
file. The error can occur on hardware. The `read` and `size` methods in
`rsk-store` set `last_err` directly from `sequential-storage`'s `fetch_item`.
The `last_error()` result represents a flash read failure.

One `rsk-piv` path already handled the consequence.
`crates/rsk-piv/src/files.rs:424-433` rewrites the management key's head
unconditionally, because after a `force_delete` "a stale AES-256 head left over a re-minted 24-byte
DEFAULT_MGM wedges the slot on the length compare". PIV's other `meta_add_slot`
sites have no such repair.

#### Deleting the value and reporting the error

Returning early with `self.meta_delete(fid)?` would leave the value
intact. That `?` would allow `delete` to exit before removing the value. Every applet shares one EF_META blob. A failed read leaves the
record's status unknown. Most callers use `let _ = fs.delete(...)`,
so a single read failure could stop deletes across the device, including
a wipe, while callers reported success.

`delete` now attempts to remove the value even if metadata removal fails.
It returns the metadata error so `Err` can describe a removed value with
a surviving record. Only `rsk-piv` creates metadata heads. Its MOVE
operation with `to = 0xFF` deletes the slot, retries a failed head removal
and reads back the key in case `remove` left it live. Either failure
returns `6581`.

#### Reset callers

All four applet reset sweeps also use `Fs::force_delete`, which discarded
the metadata result with `let _ =`. PIV's `wipe_piv` visited the same FIDs.
RESET could return `9000` while a head survived. This left
`BugDeleteHidesFaultedDrop` active at the third deleter on the P0-launch
reset path even after the `delete` fix.

`force_delete` now reports the metadata result. Its contract distinguishes
three outcomes from `delete`'s. Both parts may be gone, the value may be
gone with a surviving record, or the medium may have refused removal and
left a live value. The tests are `a_faulted_metadata_drop_is_reported_by_force_delete_too`
at the `Fs` layer and `a_reset_answers_for_the_heads_it_could_not_drop`
at the APDU layer.

**What GET METADATA returns.** PIV uses the head alone to check existence.
An EC slot returns `9000` with the head and cached public point. An RSA
slot returns `6400` because its modulus comes from the key. Neither
returns `6A88`. Restoring `has_key` would cost a flash fetch per slot on
every `ykman piv info`. Both producers report this rare state when it occurs.

**Why the sweep separates results.** The first repair described three
outcomes but encoded only two. All four sweeps propagated the error with
`?`. A failed read of the shared EF_META blob stopped `authenticatorReset`
after one file, at the same FID on each retry. `EF_KEY_DEV_ENC`, the
soft lock's wrapped seed, survived along with every credential.

The sweeps now use
[`Fs::force_delete_halves`](https://github.com/TheMaxMur/RS-Key/blob/main/crates/rsk-fs/src/fs.rs)
to handle the two results separately. A failed backend removal stops
the sweep because `for_each_key` yields the same FID again. A metadata
failure is reported at the end of the range. Tests in all four applets
require both an empty range and an error response. Checking status alone
also passed on the version that aborted early.

#### Caller checks

[`assurance/deleters.toml`](https://github.com/TheMaxMur/RS-Key/blob/main/assurance/deleters.toml)
records which callers may discard the result and which must handle it. Each
decision names the file, enclosing function and call, including any error
conversion. If the same call occurs twice, `within` identifies the block.

`scripts/checks/deleter_gate.py` matches those decisions to Rust callers in
both directions. It skips fuzz targets, test and Kani siblings, and checks
backend removals inside `rsk-fs` separately. A new caller, an ambiguous match
or a `must-read` caller that starts discarding errors fails the
`delete-caller dispositions` check. The check also verifies that only
`rsk-piv` creates metadata heads, the premise behind each `drops-head` decision.

#### Model and regression tests

Commit `41c3b70` added a medium-error alternative to `RSKeyStore!Delete`
with one backend write and no cut point. `NoOrphanedMetadata` still applies
when the drop succeeds. `NoSilentOrphan` (SEC-STORE-006) forbids returning
`Ok` after a failed drop. The sweep's fifth recorder checks this in `Fs`.

`StoreSolo_BugDeleteHidesFaultedDrop.cfg` demonstrates reachability.
The first violation of `NoSilentOrphan` occurred at 43 distinct states with
one worker, 61 with two and 74–76 with four. The search stops at the first
violation. The verdict and invariant matter more than the varying counts.

The PR gate carries the same clauses at concrete FIDs
(`a_cache_write_moves_one_fid_and_no_other_across_three_bytes` and
`a_faulted_confirm_caches_nothing_and_a_clean_one_caches_the_answer`).
These tests keep the clauses covered on each PR in case a rename removes
a weekly proof. They check a window of 24 consecutive FIDs. Replacing
`>> 3` with `>> 2` or `& 7` with `& 3` aliases different pairs.
Testing a single pair could miss either error.
