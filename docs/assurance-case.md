<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Assurance case

**RS-Key is not formally verified.** Start with a claim below. Match it to a
property in the [evidence vector](assurance-vector.md), then check
the [bounds](assurance-bounds.md) for the method used.

The six claims below depend on the [threat model](#the-threat-model-in-brief)
and the [trust boundaries](#trust-boundaries). For the evidence behind
each defense, see the [implementation checks](#common-implementation-weaknesses-and-what-stops-them).
Read the [residual risks](#residuals) before relying on a claim.

## What is claimed

1. **Secret export.** The FIDO master seed, resident passkeys, OpenPGP and
   PIV private keys, OATH and OTP secrets, and stored PINs stay on the
   device. The only USB command that exports any of these secrets is the
   owner-initiated [seed backup](guides/seed-backup.md) for the FIDO
   master seed. See the [threat model](threat-model.md#seed-backup-the-deliberate-exception).
2. **Authorization.** Before using a key, the device enforces the protocol's
   requirements for PIN or UV, touch, OpenPGP UIF or PIV management-key
   authorization. The device consumes any single-use authorization before
   touching the key.
3. **Host input.** Memory-safe parsers process or reject USB input. The
   security claim covers memory corruption, stalled transports and state
   changes that would weaken protection on the next boot.
4. **Interrupted writes.** Even if the host chooses when to cut power, an
   interrupted write must leave the old or the new value. Committed records
   must remain readable and access checks must survive reboot.
5. **Flash dumps.** Once the OTP master key is burned, a flash image alone
   cannot reveal the secrets it protects. Before the burn, an attacker with
   the chip can reconstruct the seal root from on-chip state
   ([production.md](production.md), [otp-fuses.md](otp-fuses.md)).
6. **Release provenance.** A published release is reproducible from this
   repository and cryptographically tied to it.

## The threat model, in brief

The [full model](threat-model.md) covers four attacker scenarios and
explains how network input reaches the device. Each layer of defense
assumes the preceding layers hold.

| Attacker | Position | Treatment |
|---|---|---|
| Hostile host | Drives every byte over USB, picks when the power dies | Defended: memory safety, protocol gates, write ordering |
| Thief with the powered-off device | Full flash image, no PIN | Defended after the OTP burn: at-rest sealing |
| Attacker who can flash firmware | Replaces the image | Defended by secure boot + anti-rollback; undefended on an unfused board |
| Physical / lab attack | Decapping, glitching, probing | **Out of scope** — the RP2350 is not a secure element |
| Network | — | No network interface exists |

A compromised host can use an unlocked key for operations the owner
already authorized. A touch establishes presence and possession and limits
the rate of operations. It cannot confirm every byte the host sends.
Invasive physical attacks lie outside the device's design assumptions.

## Trust boundaries

### B1. USB cable

Treat CTAPHID frames, CCID bulk data, ISO-7816 APDUs and CTAP2 CBOR as
attacker-controlled. Fuzz targets exercise these parsers. Responses such
as status words and signatures keep key material on the device, subject
to the seed-export exception above.

### B2. Transport and worker

USB and the transports run on a high-priority interrupt executor. A single
worker task on the thread executor dispatches applets and owns flash and
the TRNG. This ownership provides synchronization without mutexes. The
transports must submit a worker request to access persistent state
([architecture.md](architecture.md#the-big-picture)).

### B3. RAM and flash

All calls that persist secrets pass through a single sealing step. It
uses `kbase = HKDF(serial_hash, otp_master_key)` for at-rest protection.
A write that bypasses this step would expose unsealed material
([architecture.md](architecture.md#flash-layout)).

### B4. Boot chain and partition table

With Secure Boot enforced, the boot ROM verifies the signed image before
execution. The image's partition table denies the USB bootloader reads and
writes over the KV range while retaining Secure access
([build.md](build.md#the-partition-table)). Provisioning and recovery finish
before the USB pull-up, so the host sees a fully initialized device
([architecture.md](architecture.md#boot-sequence)).

### B5. Owner

The owner supplies a PIN or touch when the protocol requires it. On
display builds, the [trusted screen](guides/display.md) also lets the
owner check the request independently of the host.

### B6. Source and artifact

Repository checks, the release workflow and signing keys connect a commit
to the image you flash. Verify the published provenance using the
[supply chain](supply-chain.md) and [release](releases.md) guides.

## Secure design principles, and where each one lands

RS-Key applies Saltzer and Schroeder's principles as follows.

**Economy of mechanism.** The `no_std` firmware uses one worker for flash
and the TRNG. An async executor replaces the second core and custom queues
that the earlier design used for this concurrency. There are no mutexes.
One exception adds complexity. RSA big integers and boxed FIDO ML-DSA
keys share a heap that wipes each block on free. Nothing else uses it.

**Fail-safe defaults.** `alwaysUv` ships on. A missing record can mean
that no PIN is set or provisioning has yet to run. Where absence would
grant access, a failed read must propagate the error or select the
restrictive result ([threat model](threat-model.md)).

**Complete mediation.** The device checks authorization at use. Each
private-key operation reads its slot's algorithm attribute again.
The retry counter charges attempts before PIN comparison so that cutting
power cannot give the caller a free guess.

**Open design.** The AGPL-3.0-only source, threat model,
[wire protocol](protocol.md) and [formal models](formal.md) are public,
including the models' failures. Only the keys need to remain secret.

**Separation of privilege.** OpenPGP separates PW1 from PW3. PIV separates
the management key from the PIN. Touch and knowledge are independent.
A person handles secure-boot signing and irreversible OTP provisioning
with separate keys outside the build.

**Least privilege.** The bootloader cannot access the KV store. Applets
have disjoint file ID ranges and each reset clears only its own records.
`cargo deny` enforces zero dependencies between applet crates
([architecture.md](architecture.md#crates)). CI jobs request minimal
permissions.

**Least common mechanism.** Counters occupy a separate KV partition, so
frequent updates avoid compacting long-lived records. The project generates
and checks the crate graph. Every dependency points to a lower tier.

**Psychological acceptability.** The LED and button indicate when the
device needs input. The trusted display shows what the owner is signing
so they can assess a request before approving it.

## Common implementation weaknesses, and what stops them

| Weakness | Why it does not happen here | Evidence |
|---|---|---|
| Memory corruption (CWE-119/125/787) | Safe `no_std` Rust; every `unsafe` site enumerated and justified | [unsafe.md](unsafe.md), fuzzing + Miri ([testing.md](testing.md)) |
| Improper input validation (CWE-20) | Every external parser is a fuzz target, with a floor in the gate so the set cannot quietly empty | [testing.md](testing.md) |
| Authentication / authorization bypass (CWE-287/862/863) | Gates spent before use; retry counters and lockout; sequence properties model-checked | [formal.md](formal.md), [assurance-matrix.md](assurance-matrix.md) |
| Weak randomness (CWE-330/338) | RP2350 hardware TRNG with health checks seeding an HMAC-DRBG; no language-default RNG in the image | [threat-model.md](threat-model.md) |
| Cleartext storage of secrets (CWE-312) | One seal chokepoint before anything reaches the store | [architecture.md](architecture.md#flash-layout) |
| Timing side channels (CWE-208) | Constant-time comparisons and blinded private-key paths, audited against the built image | [ct-audit.md](ct-audit.md) |
| Secrets left in memory (CWE-226) | Zeroization on the paths that hold key material | [threat-model.md](threat-model.md#zeroization) |
| Torn write / interrupted state (CWE-367 family) | Per-operation write ordering, stated where the code does it; refinement proofs over the store and reset | [store-refinement.md](store-refinement.md), [reset-refinement.md](reset-refinement.md) |
| Downgrade and rollback (CWE-757) | Secure boot plus the OTP anti-rollback epoch; `bcdDevice` names the build precisely | [anti-rollback.md](anti-rollback.md) |
| Hardcoded credentials (CWE-798) | Test keys exist only behind explicit build knobs; `betterleaks` runs in the pre-commit hook and in the one CI job no change can skip | [build.md](build.md) |
| Vulnerable dependencies (CWE-1395) | `cargo audit`, `cargo deny` and `cargo vet` in the gate; pinned lockfiles; git dependencies restricted | [threat-model.md](threat-model.md#supply-chain--process) |

The checks above run on each change. The following limits still apply.

## Residuals

- **Physical and lab attacks.** The RP2350 lacks a secure element.
  Invasive attacks fall outside the model ([limitations.md](limitations.md)).
- **Compromised host.** While the key is unlocked, the host can use
  authorized operations subject to the touch rate limit.
- **Before OTP provisioning.** An attacker with the chip can reconstruct
  the at-rest root.
- **Hand-written cryptography.** The `rsk-mldsa` constant-time assessment
  covers branch-free reductions, masked norm checks and the absence of
  secret division in source. Machine-code behavior remains unproven.
  None of the post-quantum code has had a third-party audit.
- **Platform assumptions.** Some [silicon assumptions](platform-assumptions.md)
  still await board measurements.
- **Read failures.** Tests and review enforce error handling at individual
  call sites. Most probes merge errors with absence. Reviewers must decide
  where the distinction matters. No automated check makes that judgment.
- **One maintainer.** Independent review is not guaranteed
  ([GOVERNANCE.md](https://github.com/RS-Key/RS-Key/blob/main/GOVERNANCE.md)).

## Checking it yourself

Run the same checks as CI without special access. See the [test layers](testing.md),
[reproduction instructions](reproducing.md) and [model scope](formal.md).
If you cannot reproduce a claim, report the discrepancy. Follow
[SECURITY.md](https://github.com/RS-Key/RS-Key/blob/main/SECURITY.md)
for exploitable issues. Open a regular issue for other discrepancies.
