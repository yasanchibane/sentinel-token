<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Assurance vector

**RS-Key is not formally verified.** See the [limitations](limitations.md) and
[threat model](threat-model.md) for the scope of these results.

Find the property ID in the table to see its model, code, evidence
bundle, dependencies and remaining gaps. A model may exclude a state,
a Rust test may exercise the transition and a board test may observe
the hardware event. Each result has its own scope.

Compare builds in the [assurance matrix](assurance-matrix.md).
For the model definitions, see [Formal model](formal.md).

<!-- assurance-vector -->

## Property and crate coverage

The registry records what each property claims. The counts below show
which source files, tests and proof harnesses reference it. A reference
does not establish that the check passed on a particular revision.

<!-- property-coverage -->

## Model and code mutations

The table covers the `Mut_*.cfg` family. RED means the model should
exhibit a counterexample. The expected code result comes from
`formal/comutants.toml`.

Run `python scripts/checks/comutate.py run` to test every registered
code change. The output lists each entry across all families. Entries
marked `unreachable` have no patch to run. The final table and its totals
cover only `Mut_*.cfg` and appear after every patch has been measured.
A tool failure or an unexpected verdict fails the run.

<!-- code-mutations -->
