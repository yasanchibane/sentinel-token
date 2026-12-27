# Limitations — what RS-Key does not do, and why

RS-Key is experimental. The project team has reviewed the firmware,
but there has been no independent security audit. Read the
[threat model](threat-model.md) for the security boundary and
[Testing](testing.md) for what the checks cover.

| Before you… | Check |
|---|---|
| Provision a board | [Seals and PINs](#seals-and-pins) and [hardware limits](#hardware--physical) |
| Upgrade or replace a key | [Backup and migration](#backup--migration) |
| Rely on counter history | [Flash storage](#flash-storage) and [audit retention](#operational) |
| Choose a client or issuer | [Protocol compatibility](#protocol--compatibility) and [algorithms](#algorithms-and-implementations) |

## Cryptography

- **RSA side-channel coverage has limits.** `rsk-rsa` uses base blinding
  and checks CRT results before returning them. In the optimized CRT
  path, the private exponent still selects a table address during
  modular exponentiation. A host observing whole-operation timing and
  a lab observing activity inside one operation are different cases.
  See the [constant-time audit](ct-audit.md) and the residual and deferred
  hardening in `PLAT-CRYPTO-002` and `PLAT-BUILD-005`.

### Flash storage

- **Integrity depends on the root.** Storage v2 authenticates expected
  records and detects damaged or missing values. Before OTP provisioning,
  its root derives from the public chip serial. A raw flash writer can
  forge authority under that root. Secure startup closes the public-root
  path when migration and the fresh flash scrub finish and page 58 is
  sealed. This does not authenticate a legacy map imported at boot after all
  v2 witnesses have been removed. See [OTP fuses](otp-fuses.md).

- **Flash rollback detection depends on RAM.** Remounting the same storage
  backend preserves the last accepted state of the main directory and
  the counter journal. If both counter banks revert to an older snapshot,
  reading a changed PIN retry count fails. Reads check the requested
  value, so unrelated changes may surface only during a write or recovery.
  A cold boot clears the in-memory state. An older valid snapshot can
  then restore earlier records and retry counts. The BOOTSEL partition
  table limits access to the store. Firmware anti-rollback applies to
  images. See
  [Flash snapshot rollback](threat-model.md#flash-snapshot-rollback-the-pin-counter-reset).

- **Legacy import remains possible after the latch.** Removing every v2
  manifest, activation item, directory and counter bank can make a raw-flash
  rewrite look like a legacy store. Boot imports that unauthenticated file set
  under the fused root. A writer can omit PINs and the export-finalized flag
  while retaining genuine sealed keys. This can reopen seed export, reset PIV
  credentials and OATH access control, or re-enable applications. Secure Boot
  does not prevent the genuine firmware from importing it. Migration remains
  enabled for existing devices; H1 is open. OpenPGP's PIN-wrapped DEK and a
  soft-locked seed without an older unlocked record retain their own protection.

- **Mirroring consumes erase cycles.** In a software NOR run of 20,000
  updates to one four-byte counter, v2 programmed 1,941,056 bytes and
  erased each of its ten counter sectors 47 times. The legacy backend
  programmed 320,628 bytes and erased each of its 32 sectors once or
  twice. The v2 run left the main payload and directory unchanged. This
  measures one write pattern. Physical endurance depends on the flash
  chip and use pattern. See [Storage and failure injection](testing.md#storage-and-failure-injection).

### Seals and PINs

- **Page 58 and the records it protects.** After the latch closes,
  device-sealed records covered by migration require the fused MKEK. An
  unreadable MKEK blocks migration at boot and prevents those records
  from opening under the public root. A legacy lock can deny BOOTSEL
  reads while the latch still awaits completion. See
  [Production setup](production.md#stage-1--otp-master-key).

- **Legacy PIN verifiers remain readable by the applets.** The verifier
  format permits a fallback to the old root after the latch closes.
  Substituting a verifier also requires flash state that the
  authenticated store will accept. A substituted verifier does not
  unwrap the original OpenPGP data-encryption key (DEK).

- **PIN-dependent migration needs the PIN.** Present each existing PIN
  or update its reference as directed during provisioning. This includes
  the PIV PUK and the OpenPGP admin PIN and resetting code, which ordinary
  use may never present. A legacy OpenPGP DEK copy can remain reachable
  through an offline guess against the old root, even after another
  reference migrated. See `PLAT-THREAT-002` in
  [Platform assumptions](platform-assumptions.md) and the
  [production procedure](production.md#stage-1--otp-master-key).

- **PIV data objects can be visible in a flash dump.** The card requires
  PIN verification to read Cardholder Fingerprints (`5FC103`), Facial
  Image (`5FC108`), Printed Information (`5FC109`) and Iris Images
  (`5FC121`) through PIV. The objects are authenticated in storage and
  their contents are plaintext. The per-object limit is 3063 bytes.
  The card stores data supplied by the host. See the [PIV guide](guides/piv.md).

### Algorithms and implementations

The `fips-profile` build applies algorithm and PIN restrictions.
The [FIPS-style profile guide](guides/fips.md) covers its validation status.

- **OpenPGP curves.** The applet supports brainpoolP256r1 and brainpoolP384r1.
  Its supported set excludes brainpoolP512r1, X448 and Ed448. The
  advertised algorithm list reflects the implemented curves.

- **RSA decryption exposes a padding result.** A host that can drive
  OpenPGP `PSO:DECIPHER` with PW1 verified can distinguish a successful
  PKCS#1 v1.5 decrypt from a refusal. That provides a padding oracle to
  an authorized caller. The unpadding code uses masks for its checks.
  Returning plaintext on success still exposes its length.
- **On-card RSA generation can be slow.** The prime search dominates
  RSA-3072 and RSA-4096. Both cores can search with the hot path in SRAM.
  Latency varies with board, build and the number of candidates rejected.
  The firmware sends keepalives while supported transports wait. See
  [RSA on core1](architecture.md#rsa-on-core1).

- **ML-DSA needs client support.** RS-Key supports ML-DSA-44, -65 and -87
  for FIDO2. `advertise-pqc` enables their advertisement in getInfo. A
  client can request the algorithms with that flag off. Unknown-algorithm
  parsing and ML-DSA credential creation are separate compatibility issues.
  Mozilla documents the former fix in `authenticator-rs` and tracks the
  latter separately. See [Build options](build.md#cargo-features) and
  [Firefox's ML-DSA issue](https://bugzilla.mozilla.org/show_bug.cgi?id=2064183).
- **ML-KEM scope.** The vendor MSE channel can combine P-256 with
  ML-KEM-768 when the host supplies an encapsulation key. Standard CTAP
  PIN/UV protocols still use P-256. See the
  [MSE protocol](protocol.md#91-the-mse-channel-0x41--0x01).

### Dependency advisories

The project reviewed the affected APIs in the root, emulator and fuzz
workspaces, including the display build. The `cargo-deny` exceptions below
apply to `heapless` 0.9.3 because these workspaces do not use the affected
paths. The firmware carries no backported fixes for them.

- **Direct users.** `rsk-fs` and `rsk-store` use `Vec<u16, _>` and
  `Vec<Entry, _>`. `Entry` implements `Copy`.
- **Transitive users.** The pinned Embassy USB, synchronization and timer
  queues and the vendored `sequential-storage` codecs use vectors, strings
  and deques. They avoid the linked-list, index-map, SPSC and pool APIs
  below. Embassy creates deques with `Deque::new()` and never calls
  `make_contiguous`.
- **Features.** The `heapless/zeroize` feature is disabled.

| Advisory | Why the affected path is not used |
|---|---|
| [RUSTSEC-2026-0574](https://rustsec.org/advisories/RUSTSEC-2026-0574) | No `SortedLinkedList` or `FindMutView::pop`. |
| [RUSTSEC-2026-0575](https://rustsec.org/advisories/RUSTSEC-2026-0575) | No heapless SPSC queue or its `peek`. |
| [RUSTSEC-2026-0576](https://rustsec.org/advisories/RUSTSEC-2026-0576) | No heapless `IndexMap::truncate`. |
| [RUSTSEC-2026-0577](https://rustsec.org/advisories/RUSTSEC-2026-0577) | No affected collection operation unwinds from an element's destructor. Firmware panics halt; host vectors contain bytes, IDs, `Copy` entries, descriptors, colors or timer/waker values with non-panicking destructors. |
| [RUSTSEC-2026-0578](https://rustsec.org/advisories/RUSTSEC-2026-0578) | No `SortedLinkedList`; its `Zeroize` implementation is not enabled. |
| [RUSTSEC-2026-0579](https://rustsec.org/advisories/RUSTSEC-2026-0579) | Deques are constructed with `new()`, never the affected full-array `TryFrom`. |
| [RUSTSEC-2026-0580](https://rustsec.org/advisories/RUSTSEC-2026-0580) | No heapless pool or its Treiber stack. |
| [RUSTSEC-2026-0581](https://rustsec.org/advisories/RUSTSEC-2026-0581) | No `Deque::make_contiguous`. |
| [RUSTSEC-2026-0582](https://rustsec.org/advisories/RUSTSEC-2026-0582) | No heapless `IndexMap::insert`, at any capacity. |

Reassess these exceptions when changing `heapless`, its consumers or their
features. Replace them with an upstream update when the dependency graph
can resolve to fixed releases.

## Backup & migration

**What a backup restores.** A seed backup recovers the deterministic FIDO
identity. Non-resident credentials work again if the client or relying
party retains their IDs. Plan separate migration or re-enrollment for
resident passkeys, OpenPGP and PIV private keys, OATH credentials and OTP
slots.

**Before finalizing.** Save the phrase or enough SLIP-39 shares. Finalizing
closes the export window. A factory reset opens a new window for a new
identity. The `fips-profile` build blocks seed export. See the
[seed backup guide](guides/seed-backup.md).

**Before updating.** Preserve `FLASH_SIZE` and `KVMAIN` on a provisioned
key. Changing either can move partitions away from existing data.
See [Build options](build.md#flash-size-and-the-memory-map).

## Hardware / physical

- **Physical and lab attacks.** The security boundary is the
  general-purpose RP2350 family. A4 addresses the original A2 boot ROM
  and OTP power-glitch findings. Direct antifuse imaging remains a
  concern, and a separate lab attack recovered a challenge secret after
  restoring Secure debug on a decapped A4. RS-Key uses chaff for the
  demonstrated paired-row readout. It still relies on Secure reads of
  page 58. The application of the debug attack to those rows is an
  inference from their access policy. See the [threat model](threat-model.md#platform-silicon-the-rp2350-security-challenges)
  and [Ledger Donjon's experiment](https://donjon.ledger.com/blog/rp2350-secure-debug-laser-fault-injection/).

- **TRNG health checks and entropy.** The firmware leaves the RP2350's
  continuous health checks enabled. Their success does not quantify
  entropy from a degraded source. A raw-source measurement under desk
  conditions is pending in `PLAT-TRNG-002`. Qualification across supply,
  temperature and process is an accepted gap in `PLAT-TRNG-003`. See
  [Platform assumptions](platform-assumptions.md).

- **Flash failures can look like absence to callers.** The storage API
  has both lossy reads and probes that distinguish absence from failure.
  Security-sensitive provisioning and authorization paths use fallible
  probes or take a restrictive path. The effect of a real interrupted
  program or erase is a separate hardware question. The supply-cut
  assumption in `PLAT-FLASH-001` is pending. See the
  [threat model](threat-model.md#1-a-hostile-host-malware-on-the-computer).

### Boot and execution

- **External-flash XIP has a time-of-check gap.** Secure Boot verifies
  the image, then the CPU fetches instructions from flash. An interposer
  on the external flash bus can serve different bytes at those stages.
  The combined firmware and its working memory exceed the available
  SRAM. RP2354 puts flash inside the package, which removes the exposed
  external flash chip from that attack path. The FIDO2 demonstration on
  Romu used Bitmerse's RS-Key port. See [Hardware](hardware.md) and the
  [RP2350 datasheet](https://datasheets.raspberrypi.com/rp2350/rp2350-datasheet.pdf).

- **TrustZone separates USB framing from Secure services.** Secure owns
  the USB controller and lifecycle, applets, storage and OTP. Non-secure
  code sees plaintext that crosses its transport, including a host PIN
  sent in a plain CCID APDU. Secure applets share one trust domain. See
  [Architecture](architecture.md#trustzone) for the boundary and
  [Testing](testing.md#trustzone-on-hardware) for the scope of board results.

- **Anti-rollback is an image policy.** The OTP version floor has 48
  one-way steps. The boot ROM checks a versioned image against the floor.
  `ROLLBACK_REQUIRED` requires a rollback version on signed images.
  See [Anti-rollback](anti-rollback.md).
- **Firmware images are signed for production and execute from flash.**
  RS-Key uses signed XIP images. The RP2350's encrypted-boot mechanism
  loads a payload into SRAM. See the
  [RP2350 datasheet](https://datasheets.raspberrypi.com/rp2350/rp2350-datasheet.pdf).

### Display clock and transfer limits

- **The display build runs beyond the nominal clock ratings.** It sets
  the RP2350 to 160 MHz, above the 150 MHz rating. The write-only PIO link
  clocks the panel at 80 MHz. The ST7789T3 specifies a minimum serial
  write cycle of 16 ns (62.5 MHz). The driver cannot read back pixels to
  detect a panel transfer error. Measurements apply to the clock and
  board used. See the [trusted display guide](guides/display.md) and
  [ST7789T3 datasheet](https://files.waveshare.com/wiki/2inch%20Capacitive%20Touch%20LCD/ST7789T3_SPEC_V1.0.pdf).

## Protocol / compatibility

### Readers and presence

- **USB identity affects discovery.** The default identity is
  `0x1209:0xF1D2` with the RS-Key reader name. `ykman` and Yubico
  Authenticator look for the Yubico reader name and use the opt-in
  `VIDPID=Yubikey5` build for interop. Linux device permissions and CCID
  driver recognition are separate from application discovery. See
  [Build options](build.md) and [Linux setup](linux.md).
- **The available presence input depends on the board.** Ordinary builds
  use BOOTSEL or a configured GPIO. The display adds on-device PIN entry
  and a named prompt for operations that require confirmation. The
  shipped builds use PINs for user verification and offer no biometric
  reader. See [Hardware](hardware.md) and the [threat model](threat-model.md).

### Attestation and issuer trust

- **FIDO attestation can identify the device.** Ordinary packed basic
  attestation carries a stable per-device certificate. A client that
  receives that certificate can correlate registrations. A CTAP client
  can request `attestationFormatsPreference: ["none"]` to omit the
  statement when enterprise attestation is not performed. An eligible
  enterprise request can return the provisioned organization's chain.
  See [Attestation](guides/attestation.md).

- **PIV attestation depends on the enrolled F9 issuer.** A management-key
  holder can replace either half. An imported issuer key can have off-card
  copies. Require a trusted chain and verify each statement. Accept one
  uncompressed issuer certificate and keep the rest of the chain on the
  verifier. PIV reset and device reset retain F9. See the
  [compatibility matrix](guides/piv.md#compatibility-with-yubikey-5).

- **OpenPGP attestation uses a device-generated identity.** Its
  certificate is self-signed. Host writes to attributes `DA` or
  certificate `FC` return `6B00`. Import and generation requests for
  the attestation slot return `6A80`. See the [OpenPGP guide](guides/openpgp.md).

### Smart-card commands

- **PIV retry budgets must be nonzero.** With PIN and management
  authentication in place, `SET RETRIES` returns `6A80` for a zero
  PIN or PUK budget and leaves the counters intact.
- **SELECT by AID accepts `P2 = 04`.** RS-Key accepts it alongside
  `P2 = 00` for clients such as PicoForge.
- **OpenPGP secure messaging is unavailable.** OpenPGP commands use
  ordinary APDUs. Access still depends on the command's PIN and presence
  policy.

## Operational

- **A logical deletion can leave old flash bytes.** Superseded records
  can remain until compaction or a scrub reclaims their sectors. OTP
  migration schedules a scrub of superseded weak-root copies and
  requires a fresh successful scrub before sealing page 58.
- **Using a stolen key depends on its remaining gates.** Someone with
  the device and its PIN can authorize the operations that PIN covers
  when they also satisfy the operation's other gates. FIDO soft-lock
  protects the seed with a separate off-device key. See
  [Soft-lock](guides/soft-lock.md) and the [threat model](threat-model.md).

**Audit retention.** The journal retains details for 128 entries. Silent
FIDO assertions, U2F authentication and configuration writes reuse their
newest matching live entry across reboots. The first timestamp and detail
remain. Saturated repeat counters lose exact totals and individual boot
boundaries.

New events can fill the window. Evicted entries still contribute to the
hash epoch, but the device cannot recover their details. Export checkpoints
and entries to an external archive for longer retention.
