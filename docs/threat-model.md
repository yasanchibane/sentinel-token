# Threat model <span id="TM-TITLE"></span>

Assume the USB host is hostile and the Non-secure firmware can execute
arbitrary privileged code. Secure code, the boot ROM and the chip's access
controls enforce the boundary. OTP provisioning and enforced Secure Boot
address separate threats from physical access to the board.

**USB boundary.** The Secure USB driver owns the controller, handles endpoint
operations and control traffic, and observes hardware resets and configuration
loss. Non-secure code handles USB classes and reassembles commands. It can
forge transport state, drop traffic and read any plaintext it carries.

Checked gateways copy commands into Secure memory. The worker and applets
parse them and apply their own authorization rules.
See [Architecture](architecture.md#trustzone) and [Testing](testing.md#trustzone-on-hardware).

![Secure USB handling, Non-secure command framing and Secure applet authorization. Separate protections cover flash dumps, BOOTSEL storage access and replacement firmware. Invasive lab attacks are outside this model.](images/threat-tiers.svg)

## Assets <span id="TM-ASSETS"></span>

| Application | Assets |
|---|---|
| FIDO | Master seed (the source of every non-resident credential) and resident passkeys |
| OpenPGP | Private keys and their DEK chain |
| PIV | Private keys |
| OATH and OTP | OATH secrets and OTP slot secrets |
| Access control | PINs |

<span id="attackers-strongest-defense-first"></span>

## Attacker capabilities <span id="TM-ATTACKERS"></span>

| Scenario | What matters |
|---|---|
| [Hostile host](#TM-HOST) | An unlocked key can perform operations the user has authorized. Check what a touch approves. |
| [Stolen, powered-off board](#TM-THIEF) | Protection depends on provisioning and which records have migrated. |
| [Replacement firmware](#TM-FLASHER) | Secure Boot and optional anti-rollback govern which images can run. |
| [Physical laboratory](#TM-PHYSICAL-OOS) | Invasive attacks fall outside the model. |
| [Network](#TM-NETWORK) | Network input reaches the key through host software. |

### 1. A hostile host (malware on the computer) <span id="TM-HOST"></span>

USB setup requests, CTAPHID frames, CCID messages, ISO-7816 APDUs and CTAP2
CBOR all originate with the host. A compromised Non-secure image can also
submit commands directly at the gateways.

- What a hostile host **can** do: drive any operation you have authorized <span id="TM-HOST-AUTHORIZED-OPS"></span>
  while the device is plugged in and unlocked (sign, decrypt, assert). A
  security key authenticates *presence and possession*, not the intent of
  every byte the host sends. Touch requirements bound the rate.

- **Memory safety.** The applet parsers and dispatch use safe Rust. The <span id="TM-HOST-MEMSAFE"></span>
  trusted code also includes low-level `unsafe` Rust and C, including the
  CMSE veneers and RSA arithmetic. See the [`unsafe` audit](unsafe.md).
- **Fuzzing.** Targets exercise parsers, applet dispatch and stateful command <span id="TM-HOST-FUZZ"></span>
  sequences. Coverage varies by path and profile. See [Testing](testing.md#fuzzing).
- **Protocol gates.** PINs/UV with retry counters and lockout, physical-touch <span id="TM-HOST-GATES"></span>
  requirements on FIDO operations and OpenPGP UIF, OATH access codes, PIV
  management-key auth.

#### What a touch approves <span id="TM-HOST-INTENT"></span>

A button confirms presence. Malware can substitute its own
request before you press it. In a FIDO presence prompt, the trusted display
shows the RP ID that the authenticator received and lets you approve or
decline on the device. A deliberate approval applies to that prompt. A
stale touch, Deny, cancellation or timeout cannot approve it. Compare the
RP ID with the site you intended to use. The browser and relying party still
determine whether an assertion is valid for the origin and challenge.
Silent `up:false` assertions can still run when policy permits and return
with UP clear. See the [trusted display guide](guides/display.md).

With the default presence policy, an eligible `up:false` assertion can
return `largeBlobKey` without interaction when the credential's
`credProtect` policy permits it. `alwaysUv` applies to requests with UP
set, and `strict-up` adds a presence check to silent probes. A host can
read the ciphertext array with `authenticatorLargeBlobs get`. The optional
`largeblob-ext` build can return the blob itself on an eligible read and
seals it at rest under a seed-derived key with the credential ID as
associated data. See the [CTAP specification](https://fidoalliance.org/specs/fido-v2.3-ps-20260226/fido-client-to-authenticator-protocol-v2.3-ps-20260226.html).

#### Configuration writes on the default build <span id="TM-HOST-CONFIG-UNGATED"></span>

The default build supports the full ykman/YubiKey-compatible admin surface.
A hostile host can change DeviceInfo, enabled applications and USB identity
without a touch or PIN. The four paths are CCID Management `WRITE CONFIG`,
FIDO vendor `CONFIG_WRITE`, CTAPHID (`0x43`) and OTP-HID (`0x15`).

**Lock code.** Set a configuration lock code (`ykman config set-lock-code`)
to require it for DeviceInfo writes on all four paths, as on a YubiKey
([protocol.md §6.2](protocol.md#62-configuration-lock)). Neither device
counts retries. Use `--generate` because an attacker can guess a memorable
code online. RS-Key also freezes its own phy and LED records until you
clear the lock. Even the correct code cannot change them while locked.

**Identity and availability.** USB serial numbers and strings are cosmetic.
Use attestation to establish device identity (§3). The enabled-applications
mask stops disabled applets from answering. It covers PIV, OpenPGP, OATH
and OTP over CCID, FIDO2 and U2F over both CTAPHID and CCID, and the OTP
keyboard.

Disabling an application causes a reversible denial of service without
exposing secrets or compromising integrity. The mask always leaves the
Management applet, FIDO vendor command and OTP-HID identify/config slots
available. Any one transport can re-enable the application, with the lock
code if set.

**Losing the code.** An attacker who sets an unknown code could block
recovery. All four writers require a touch to set the first code. A YubiKey
5.8.0 allows that change without a touch. BOOTSEL cannot show which prompt
you approved. Set your own code during provisioning so later changes
require the current code. Without it, recovery requires a factory reset on
the display build or an `rsk-wipe` erase. Both destroy every credential.

**Flash wear.** Repeated changes consume flash endurance. Vendor and FIDO
paths skip unchanged records, but a host can send distinct values. Wear
depends on workload and flash geometry.

For operator approval on writes, build and flash **`firmware-strict-config`**.
It restores the presence/PIN checks and refuses ungated transport writes
([build.md](build.md)). The runtime flash flag `EF_HARDENED` is separate.

#### FIDO access over HID and CCID <span id="TM-HOST-TWO-TRANSPORTS"></span>

CTAP2 and U2F run over CTAPHID and [CTAP over CCID](protocol.md#53-ctap-over-ccid).
A process with `pcscd` access can use the full CTAP interface without an
exclusive HID handle or the checks a browser or Windows WebAuthn applies
to its own FIDO path. Client and driver binding vary by host. Treat an
enabled CCID interface as exposed to anyone with card access.

Both transports use one applet and one `FidoState`. The same PIN,
pinUvAuthToken and physical touch requirements apply. The PIN/UV token,
credential-management walk and per-boot PIN-mismatch budget are shared.
Separate states would allow `PIN_MISMATCH_LIMIT` guesses on each transport
per power cycle, undermining the restart protection in §6.5.5.6. Both paths
receive the same `&RefCell<FidoState>`. The test
`both_transports_answer_from_one_session_state` checks this.

Use `ykman config usb --disable fido2` or `--disable u2f` to disable the
corresponding application on both transports. The mask treats them separately.

#### Interrupted flash writes <span id="TM-HOST-POWER-CUT"></span>

The board runs on USB power without a reserve. The host controls operations
and can cut power at the cable or hub during a chosen write. An accidental
disconnect has the same effect. An applet operation can span several `Fs`
writes without a transaction, so power can fail between any two writes.

**Required behavior.** An interrupted write must leave either the old or the
new value. Earlier commits must remain readable. A partial delete must
never leave metadata for a removed value. Authorization must survive
reboot. In particular, an interrupted `authenticatorReset` must never leave
a usable credential after removing its PIN or `alwaysUv` record.

**Write order.** `Fs::delete` removes metadata before the value. Registration
writes `EF_RP` before the credential. A reset deletes the seed before
anything derived from it. These rules assume that an interrupted NOR
write leaves the old bytes or detectably bad ones.
`PLAT-FLASH-001` remains pending a real supply-cut test
on hardware. See [Platform assumptions](platform-assumptions.md).

**Scope: the interrupted write.** A cut can also leave a partially
programmed item header that consistently fails to read. The store walk
explicitly skips that error. The next section covers read failures.

#### Failed reads and missing records <span id="TM-HOST-READ-FAULT"></span>

A probe can find a value, report a missing key or fail. `Storage::read` and
`Storage::size` return `None` for both absence and failure. Callers need
`last_error` to distinguish them. Mistaking an error for absence can make
the device appear to have no PIN, no access restriction or no provisioning.

**Observed before the fix.** A failed `EF_PIN` probe during an unauthenticated
PIV `SELECT` replaced the owner's PIN with the factory PIN.
`VERIFY 123456` then returned `9000`. The same fault on the management-key
slot regenerated the default management key.

**Store guarantees.** A failed probe never caches an absence for the
rest of the boot. An interrupted enumeration leaves unvisited keys
undecided. Each guarantee belongs to one function cited in the store
refinement.

**Caller responsibility.** If absence would allow a write over configured
material or open a gate, the caller must propagate the error or choose
the restrictive outcome where safe. Each call site needs a test for
what becomes possible when a present record appears absent. No automated
check classifies all callers. Most probes still merge the two outcomes
where the cost is a missing status field or a repeated repair.

**Scope.** These rules apply regardless of the cause. The store walk
skips `Error::Corrupted` for a partially programmed item header and
continues. An interrupted page erase can leave a marker pair reported as
`Corrupted` that reaches a per-key probe in the source. Hardware reachability
and the host's control over these faults remain unmeasured.

#### Credential discovery and revocation <span id="TM-HOST-CRED-REVOCABLE"></span>

Resident credentials live in `EF_CRED`. Both `enumerateRPs` and the
trusted-display Passkeys view use `EF_RP` to find them. Without that index
entry a credential can still sign through `getAssertion` while remaining
invisible in both views. A host that already knows the rpIdHash can use
`enumerateCredentials` and `deleteCredential` to scan `EF_CRED` directly.

Registration for the same (rp, user) reuses the existing record and
leaves the index missing (audit run-35). Registration therefore writes
the `EF_RP` entry first. Credential management deletes the credential before updating
the count.

**Reset and recovery.** Reset deletes the seed first, then sweeps the ring
in storage order. It reaches `EF_RP` before `EF_CRED`. A cut can strand a
credential after seed removal or leave an `EF_RP` entry with no credentials.
After a successful credential scan, boot corrects counts and removes empty
RP entries. It cannot reconstruct missing `EF_RP` entries.

#### OpenPGP algorithm changes <span id="TM-HOST-ALGO-CHANGE"></span>

PW3 authorizes a slot attribute change through `PUT DATA`. For each slot,
the card reads that record again at the moment of every *private-key*
operation: `PSO:CDS`, the asymmetric arm of `PSO:DECIPHER` and `INTERNAL
AUTHENTICATE` take one byte of it to decide whether the slot is RSA or EC
before they touch the key. Symmetric `PSO:DECIPHER` requests starting with
`0x02` and all `PSO:ENCIPHER` requests use `EF_AES_KEY` and return before
the attribute read.

The stored key blob determines the curve or modulus size. A change across
families fails to parse the old blob. Within a family, a surviving key
could still sign or decipher while `GET DATA` reports new parameters, for
example after a change from Ed25519 to P-256 or RSA-2048 to RSA-4096.

**Invalidation.** When `PUT DATA` changes `C1`/`C2`/`C3`, the card
drops that slot's private key and the stored public key it would go on serving
*first* — whenever the store reports the slot present — and only then writes the
new value. A key the present cache reads absent while the backend still holds it
is not dropped, and the attribute goes in over it.

An unreadable attribute or key slot, or a failed deletion, returns `6581`
without writing the attribute. Direct `PUT DATA` to the internal EF returns
`6B00` even under PW3. Only `C1`/`C2`/`C3` can change the attribute. Writing
the effective value again preserves the key. Both sides of the comparison
use RSA-2048 for an absent attribute.

**Limits.** The fingerprint DOs survive deletion. `C5` can still report
the old fingerprint until overwritten. `TERMINATE DF` clears attributes
and keys in flash-ring order. A partial factory reset can leave a key
with a cleared attribute and returns `6581`.

`GENERATE` and `IMPORT` read the attribute and create or accept the key
in one command, except for two-step RSA generation. That process reads
the attribute at the start of prime search only. The worker serializes
commands to close the gap before storage. The applet alone cannot do so.

#### Yubico OTP replay protection <span id="TM-HOST-OTP-REPLAY"></span>

A hostile host sees every OTP typed into the focused application. A validation
server rejects a ticket unless its encrypted counter pair exceeds the
last pair for that public ID. The pair consists of a persistent 15-bit
use counter and a one-byte session counter in RAM.

**Normal use.** A press emits the current pair, then advances the session
counter. Wrapping past 255 advances the persistent counter. A newly
configured slot writes `0 → 1` before creating its first ticket. That
initial write in `ticket.rs` cannot reach the ceiling. The two paths that
can reach it, wrap and first use after boot, share one module.

**After boot.** Every warm or cold boot clears the session counter. The
first press of a plain Yubico-OTP slot advances the persistent counter
before typing, as on a YubiKey. HOTP, short and static slots are exempt,
as are slots already at the ceiling. A reboot alone consumes no counter
values. A failed read or advance suppresses the ticket and leaves the
advance pending. Persistent failures make the slot unavailable until
the store recovers, preventing reuse of an old pair.

**Slot changes.** `UPDATE` and boot seal migration preserve the counter.
`SWAP` leaves the stored counter alone too — but it moves the record to the
*other* slot index, and the RAM half travels with it, because the pair belongs
to the public id inside the record and not to the slot number that record
happens to sit at.

**Three residuals, and the rule above hides none of them.**

At the ceiling, both paths stop advancing the persistent counter. The key
keeps typing, so pairs repeat every 256 presses and on each boot.

Re-provisioning with `CONFIGURE` resets the counter to zero. The slot access
code gates this operation whenever the existing record reads back.

And the move that carries the pair is not atomic: `SWAP` writes the two records one after the
other and swaps the RAM halves only once both are through, with nothing to undo
a step that failed. A refused second write answers `6581` with the first already
landed, and so does a refused delete — the answer is read now, but where the
record write has already gone in it buys the report and not the state. That
direction still leaves one public id in two slots with only one of the two
session halves its own, and the other slot can then type a position that id has
already typed this power cycle — which a plain `ykman otp swap` reaches
unauthenticated, an unprotected slot's stored access code being all-zero.

### 2. A thief with the powered-off device (at-rest) <span id="TM-THIEF"></span>

- **Secret records.** The FIDO seed, attestation scalar and persistent UV <span id="TM-THIEF-SEALED"></span>
  token use ChaCha20-Poly1305. PIV keys and OATH and OTP secret records use
  AES-256-GCM. Their keys derive from the device root `kbase`. OpenPGP private
  keys use a separate AES-256-GCM data-encryption key (DEK) wrapped under
  PIN-derived keys. The store also authenticates record authority and contents.
  Before OTP, that authority uses the public serial root. The completed latch
  requires OTP-backed authority for v2 records. Legacy import can create that
  authority from an unauthenticated file set after all v2 witnesses are removed;
  see the legacy-import limitation below. A flash image can contain public metadata.
- **OTP master key.** Before provisioning, `kbase` derives from the public chip <span id="TM-THIEF-OTP-ROOT"></span>
  serial. A flash dump and that serial let an attacker recover device-sealed
  records and try guesses offline against legacy PIN verifiers. After
  migration under a fused MKEK, recovery from flash alone requires that MKEK.
  A PIN-derived record can stay on the public root until its PIN or resetting
  code is presented. See `PLAT-THREAT-002` and [Production setup](production.md#stage-1--otp-master-key).
- **Page-58 latch.** Before the latch, a raw flash writer can plant a record <span id="TM-THIEF-SEAL-FORGERY"></span>
  under a public pre-OTP key that migration would then re-seal under the
  fused root. Secure startup completes the latch after the migration checks
  pass and a fresh flash scrub succeeds. The completed lock denies BOOTSEL
  and Non-secure access and leaves Secure firmware read-only access. A
  per-boot software lock already denies Non-secure access before the launch
  of Non-secure firmware. See [OTP fuses](otp-fuses.md).

  After the latch takes effect, device-sealed records covered by migration
  reject the pre-OTP and legacy cleartext formats. An unreadable fused root
  fails closed. Older locks that leave Secure writes enabled still need the
  current startup checks to complete the latch. PIN verifiers keep their
  pre-burn arm because their format does not identify the root. This includes
  the FIDO PIN, the display's device PIN, the PIV PIN and PUK, OpenPGP's PW1,
  PW3 and resetting code with their DEK copies, and the OATH OTP PIN. The
  fallback is a property of the verifier format. Changing a verifier in the
  authenticated store also requires a record and authority that the store
  accepts. A substituted PIN verifier by itself cannot unwrap the OpenPGP DEK.
  An unreadable fused MKEK blocks boot migration and is reported by
  READ `1E/07` as `FFFE`.
  **Legacy-import downgrade (open H1).** The latch does not record whether
  storage v2 was activated. A raw-flash writer who removes all v2 witnesses can
  supply a legacy map which boot imports and authenticates under the fused root.
  Omitting PIN, retry or export-finalized records can reset access controls while
  genuine sealed secrets survive. Seed export can then disclose the existing seed
  with presence, including after `finalize`. PIV defaults, OATH access control and
  application configuration are also affected. Secure Boot verifies the firmware,
  which performs this import itself. Compatibility with old stores is retained;
  this attack is not covered by the store-integrity claim. See
  [Limitations](limitations.md#flash-storage).
- **Soft-lock.** The seed is wrapped with ChaCha20-Poly1305 under a 32-byte <span id="TM-THIEF-SOFTLOCK"></span>
  key supplied by the user. Operations that need the seed remain locked until
  that key is presented over an encrypted channel. A successful unlock keeps
  the seed in Secure RAM for use until it is cleared. See the [Soft-lock guide](guides/soft-lock.md).
- Caveat: superseded records linger. The flash log is append-only, so <span id="TM-THIEF-REMNANTS"></span>
  re-sealing or deleting a secret leaves the old copy on flash until its page
  is reclaimed. Two cases differ in how much that matters:
  - The **OTP-burn migration** supersedes the *pre-OTP* seed, which was sealed <span id="TM-THIEF-REMNANT-SCRUB"></span>
    under the chip-serial-only root (no fuse secret), and the persistent `pcmr`
    grant, which provisioning mints at the first boot under that same root. Left
    alone, a flash dump plus the chip id would recover them, bypassing the burn.
    Boot runs a compaction lap before USB attach. Migration re-arms the
    `EF_HARDENED` marker when it replaces a record. Sealing page 58 requires
    successful migration and a fresh scrub, so an interrupted pass can leave
    the migration pending on a later boot.
  - The **soft-lock** transition leaves the same kind of lingering record, but <span id="TM-THIEF-REMNANT-SOFTLOCK"></span>
    on a provisioned device it is already sealed under the fused root (moot
    against anything short of a fused-key compromise), so soft-lock's at-rest
    guarantee simply hardens over time as natural compaction overwrites it.
- **FIDO seed and PIN.** The current seed format uses the device root so <span id="TM-THIEF-SEED-NOT-PIN-WRAPPED"></span>
  UP-only operations such as U2F can work from a cold boot. The FIDO PIN
  controls use where policy requires UV. Soft-lock adds a separate wrapping
  key supplied by the user.

### 3. An attacker who can flash their own firmware <span id="TM-FLASHER"></span>

- **Secure Boot.** When enforced, the boot ROM authenticates the complete <span id="TM-FLASHER-SECURE-BOOT"></span>
  combined image, including both worlds and the embedded partition table,
  using the enabled signing keys. The production procedure also provisions
  debug restrictions and glitch detectors. See [Production setup](production.md).
- **Anti-rollback** ([anti-rollback.md](anti-rollback.md), optional): with <span id="TM-FLASHER-ANTI-ROLLBACK"></span>
  `ROLLBACK_REQUIRED` fused, images below your board's rollback floor (or
  carrying no version at all, i.e. anything sealed before the feature) no
  longer boot. A kept copy of an old signed release with a since-fixed bug
  stops being a downgrade path.
- Before secure boot is enabled, this attacker wins against the OTP tier: <span id="TM-FLASHER-PRE-SECURE-BOOT"></span>
  their firmware reads the MKEK exactly like ours does. That is why the
  production page calls the two stages one story.
- The **USB/smartcard identity** (VID/PID, manufacturer, product, OpenPGP AID <span id="TM-FLASHER-IDENTITY-COSMETIC"></span>
  vendor) is fully host-configurable at runtime via the phy record and is not an
  authenticity signal: a phy write that sets the Yubico VID makes a stock key
  present a full Yubico identity, and the manufacturer/product strings are also
  settable outright (phy tags `0x0F` / `0x09`), so any VID can carry any vendor
  name. On the **default build these config writes are ungated** (no touch, no
  PIN — see §1); `firmware-strict-config` re-gates them. Treat the identity as
  cosmetic, never as proof a device is genuine — attestation (device-key / org
  cert) is the authenticity mechanism, and it is unaffected by any config write.

### 4. Physical / lab attacks — OUT OF SCOPE <span id="TM-PHYSICAL-OOS"></span>

Decapping, microprobing, advanced fault injection beyond the RP2350's glitch
detectors, power/EM side channels, and the **XIP TOCTOU**: interposing on the
QSPI bus to serve the genuine image to secure boot's verifier and a tampered one
to the CPU, since nothing binds checked bytes to executed bytes and the image is
too large to verify-in-place from SRAM. An in-package-flash part (RP2354) leaves
no discrete flash chip to tap, raising a reliable swap to decap-class effort. The
RP2350 is not a secure element and RS-Key does not pretend otherwise. If your
threat model includes a funded lab, buy a certified key.

**RSA timing.** The RSA private operation selects a memory address for
each four-bit modexp window of `dP`/`dQ`. PIV GENERAL AUTHENTICATE and
OpenPGP PSO:CDS / INTERNAL AUTHENTICATE / DECIPHER all drive it over USB against
a long-lived key, and the per-operation blinding randomises the base, never the
exponent. A time-resolved power/EM observation within one operation falls
outside the model. The §1 attacker can still time whole operations. That
observer remains in scope and receives one scalar per signature over an exponent that never changes. Severity, the reasoning
and what would re-open it are registered as `PLAT-CRYPTO-002`, and the hardening
that would remove it is `PLAT-BUILD-005`, deferred with a stated price
([platform-assumptions.md](platform-assumptions.md), [ct-audit.md](ct-audit.md)).

### 5. Network <span id="TM-NETWORK"></span>

The firmware exposes its interfaces over USB. Network-originated input
reaches the device through host software.

## Flash snapshot rollback (the PIN-counter reset) <span id="TM-ROLLBACK"></span>

Reported by Token2 ([issue #37](https://github.com/TheMaxMur/RS-Key/issues/37),
[advisory PDF](https://github.com/user-attachments/files/30152894/T2-SA-RP2350-Dec2025.pdf)).
An attacker who can physically read and rewrite flash may be able to
restore an earlier PIN retry budget across a cold boot. This can allow
more on-device guesses for the FIDO PIN, PIV PIN/PUK, OpenPGP PINs and
OATH OTP PIN. A reboot also clears any separate per-boot retry state.

**While the store is running.** The main directory and the counter journal
each keep their own authenticated state in RAM. For counters, this includes
the sequence number and a digest of the counter directory. Remounting the
same storage backend preserves this state. Even if both counter banks
agree on an older value, reading the changed counter returns a storage
error. A read of an unchanged entry can still succeed without accepting
the older journal.

**After a cold boot.** The new backend reconstructs that state from flash.
An older snapshot can still authenticate on the same chip. The counter
banks can restore earlier counts without changes to KVMAIN if they still
match the store epoch and root key. For counters bound to an owner record,
the owner's generation must also match.

Firmware anti-rollback checks the image version. The store has no
independent, persistent record of the latest retry budget. See
[Limitations](limitations.md) and
[Anti-rollback](anti-rollback.md).

- **Partition table.** The default build embeds an RP2350 <span id="TM-ROLLBACK-PARTITION"></span>
  partition table that fences the KV store off from the USB bootloader. `picotool save` and
  `picotool load` over that range answer `permission failure` — enforced by the bootrom, not
  by us — while the running firmware keeps `secure: rw` and full access to its own data. The
  default BOOTSEL path rejects those direct store reads and writes. The
  diagnostic `--no-partition-table` build omits that fence.

  With Secure Boot enforced, altering the table in a signed image breaks
  image authentication. An older image signed by an accepted key can still
  replace the fence if the rollback policy allows it. Without enforcement,
  an attacker can install their own image with a permissive table. The fence
  covers BOOTSEL access to the store. Direct flash access can bypass it.
- **OTP-seeded PIN verifier.** A FIDO PIN verifier created or migrated under <span id="TM-ROLLBACK-VERIFIER"></span>
  the fused root derives from `HKDF(serial_hash, HMAC(kbase, pin))`. A flash
  dump alone lacks the MKEK needed to check guesses against that verifier.
  Legacy verifiers that still use the public root retain their offline risk.
- **`strong-pin` / `fips-profile` builds** (opt-in). Raise the clientPIN floor to six code <span id="TM-ROLLBACK-PIN-ENTROPY"></span>
  points and reject common patterns such as repeated digits and `123456`.
  This raises the cost of guessing, which still depends on the chosen PIN
  and the attacker's access. See [Build options](build.md).
- **Soft-lock** (opt-in). The FIDO seed is wrapped under a key only you hold <span id="TM-ROLLBACK-SOFTLOCK"></span>
  ([guides/soft-lock.md](guides/soft-lock.md)), so a brute-forced PIN yields nothing until you
  present it. It covers the FIDO seed; the PIV, OpenPGP and OATH counters stay
  rollback-resettable.

The durable defense on a general-purpose MCU is PIN entropy, plus the soft-lock second factor
for the FIDO seed. A device left in an attacker's hands, protected only by a short PIN, is not
safe here. This is the same boundary as ["anyone with the device and your PIN is
you"](limitations.md).

## Platform silicon: the RP2350 security challenges <span id="TM-SILICON"></span>

Raspberry Pi has publicly stress-tested the RP2350 die. The results bound
RS-Key's physical-attack posture.

**Challenge 1 broke the A2 stepping** ([results][c1]). The task was to extract an
OTP secret from a board running secure boot. The winning attacks:

- **Aedan Cullen**: voltage glitch on the `USB_OTP_VDD` rail, reading OTP <span id="TM-SILICON-CULLEN"></span>
  secrets out of the guarded path (erratum E16) ([writeup][cullen], [talk][c38c3]).
- **Marius Muench**: a glitch plus a boot-ROM flaw, bypassing secure boot to run <span id="TM-SILICON-MUENCH"></span>
  unsigned code.
- **Kévin Courdesses**: laser fault injection corrupting the boot-time signature <span id="TM-SILICON-COURDESSES"></span>
  check (erratum E24) ([writeup][courk]).
- **IOActive**: focused-ion-beam (FIB) plus passive voltage contrast (PVC), <span id="TM-SILICON-IOACTIVE"></span>
  reading the antifuse array directly: the bitwise OR of two physically paired
  bitcell rows ([writeup][ioactive]).

The first three are comparatively cheap fault / boot-ROM attacks. The IOActive
readout needs FIB-class lab equipment (a tool worth hundreds of thousands of
dollars, one to two days per target) and applies to *every* device built on the
Synopsys `dwc_nvm_ts40*` antifuse IP on TSMC's 40 nm node, an antifuse property,
not an RP2350-specific defect.

**A4 addresses the original fault and boot-ROM attacks.** It replaces the
affected boot ROM and changes the OTP power-glitch circuitry. The direct
antifuse readout remains applicable. RS-Key uses OTP chaff to address the
demonstrated paired-row readout. Raspberry Pi's second challenge targets
side channels in the boot ROM's AES implementation. See the [A4 announcement][a4],
[second challenge][c2] and [OTP fuses](otp-fuses.md).

**A4 does not stop a laser from turning debug back on** ([Ledger Donjon][donjon]).
On a decapped A4, photon-emission imaging located the `DEBUGEN` register and
laser pulses set the bits that restore Secure debug, despite
`CRIT1.DEBUG_DISABLE` and `DEBUGEN_LOCK`; a rescue reset then stops the chip in
the boot ROM before any firmware runs, and the OTP reads out. About $250k of
equipment. Raspberry Pi will not respin: the attack is destructive, and with
per-device keys it has single-device scope ([response][rpi-laser]).

**What this means for RS-Key.** The project has board records from A2 and A4.
The Donjon experiment read its challenge secret from page 48. It also shows
why an attacker who restores Secure debug could read RS-Key's MKEK and DEVK
on page 58. Our completed latch still permits Secure reads, and a logical
debug read can recover the real rows despite chaff. That application to
RS-Key follows from the access policy. The published experiment used the
challenge firmware. A recovered MKEK exposes device-sealed records from that
board and enables offline PIN guessing against verifiers derived from it.
A soft-locked seed still depends on its separate off-device key while it is
locked. An organization attestation key shared across a fleet can extend the
impact beyond one device. See [Ledger Donjon][donjon], [Testing](testing.md#trustzone-on-hardware)
and [Attestation](guides/attestation.md).

A [PQ enterprise leaf](guides/attestation.md#enroll-a-post-quantum-enterprise-key)
identifies a device across managed registrations. A host permitted to request
type 2 EA controls disclosure. Neither proof of possession nor a self-signed
registration establishes genuine hardware, secure boot, or an approved firmware
build. A virtual key and its storage can be copied. Test issuers must never be
trusted in production. The issuer authenticates enrollment, and the RP enforces
trust anchors, revocation and algorithm policy. Clearing EA on a key does not
invalidate credentials already enrolled with a server.

[c1]: https://www.raspberrypi.com/news/security-through-transparency-rp2350-hacking-challenge-results-are-in/
[a4]: https://www.raspberrypi.com/news/rp2350-a4-rp2354-and-a-new-hacking-challenge/
[c2]: https://www.raspberrypi.com/news/rp2350-hacking-challenge-2-less-randomisation-more-correlation/
[cullen]: https://github.com/aedancullen/hacking-the-rp2350
[c38c3]: https://media.ccc.de/v/38c3-hacking-the-rp2350
[courk]: https://courk.cc/rp2350-challenge-laser
[ioactive]: https://www.ioactive.com/raspberry-pi-2350-hacking-challenge/
[donjon]: https://donjon.ledger.com/blog/rp2350-secure-debug-laser-fault-injection/
[rpi-laser]: https://www.raspberrypi.com/news/everything-is-better-with-lasers/

## Seed backup (the deliberate exception) <span id="TM-SEED-BACKUP"></span>

Host export sends the FIDO seed over an ephemeral channel using P-256 ECDH,
HKDF and ChaCha20-Poly1305. The channel can add an ML-KEM-768 shared secret.
The export request also requires presence and authorization with the
configured PIN. While the export window is open, export can be repeated.
`finalize` requires a separate authorization and closes the window until a
factory reset. The `fips-profile` build refuses export.

A configured clientPIN requires its PIN/UV token. A configured device PIN
independently requires entry on the trusted display, including when a host has
set a clientPIN. With neither configured, the PIN gate passes and presence is
still required. A device PIN that the current image cannot collect returns an
error. The export token authenticates the MSE device public key as well as the
subcommand and parameters, so authorization for one handshake cannot export to
a replacement handshake. Finalization and PIN policy remain vulnerable to the
raw-flash legacy-import downgrade described in open H1 above.

**Host backup.** Use a trusted machine. The host sees the plaintext seed
even though the transport is encrypted. Restore seals the seed under the
destination chip's root. Only the deterministic identity transfers.
Resident passkeys, OpenPGP and PIV keys stay outside this backup.

**Trusted-display backup.** The device can show BIP-39 words or SLIP-39
shares on its own screen. It converts the seed locally without sending
it over USB. Protect the screen from cameras and anyone watching.

Set and re-enter a **device PIN**, then hold to confirm the "no one
watching" warning. The same one-time window applies. Sealing closes it,
and the `fips-profile` build disables this feature. The panel clears
after a short idle period. The device wipes the seed and words from RAM
on exit.

```mermaid
sequenceDiagram
    participant U as You
    participant H as Host
    participant D as Authenticator
    H->>D: MSE with P-256 public key<br/>and optional ML-KEM key
    D-->>H: P-256 public key<br/>and optional ML-KEM ciphertext
    Note over H,D: Derive the channel key with HKDF
    H->>D: BACKUP_EXPORT<br/>PIN/UV auth when FIDO PIN is set
    opt Device PIN only
        U->>D: Enter PIN on the display
    end
    U->>D: Approve seed export
    D-->>H: Seed encrypted with ChaCha20-Poly1305
    Note over H: Host decrypts the seed
    H-->>U: BIP-39 words or SLIP-39 shares
    H->>D: BACKUP_FINALIZE<br/>Apply configured PIN policy
    U->>D: Approve closing the export window
    D-->>H: Export window closed
```

## Zeroization <span id="TM-ZEROIZATION"></span>

Session teardown wipes PIN/UV tokens. Transient copies in `Secret` or under a
`WipeGuard` are wiped when their scopes end, including error returns. The
firmware also scrubs transport and exchange buffers at their reuse or
revocation points. Non-secure code can observe a plaintext PIN sent over
CCID before the buffers are scrubbed. Secure startup and operations that
need the MKEK or DEVK read the fused keys on demand into temporary buffers.
Secure code execution can call the same OTP readers.

Accepted residuals: `Copy` temporaries inside RustCrypto curve arithmetic and
digest internals, in stack slots until the work that made them is done: core0's
dead stack is zeroed after each request, keyboard OTP frame, typed ticket and
panel flow, and core1's after each prime search (`firmware/src/sweep.rs`). The
few hundred bytes above the shallowest of those callers — the tasks' own poll
frames, interrupt frames taken while the worker idles — no sweep reaches.

The working buffers `num-bigint-dig` allocates inside its own
arithmetic — a division's, a modular inverse's, a modular exponentiation's — it
frees unwiped; `rsk-rsa` holds a key's values, its blinding values and a private
operation's result and intermediates in a `Secret` or a key type whose `Drop`
wipes them, except the primes and `d` of a key `RsaKey::from_p_q` refuses.

The heap closes both for what it holds: it wipes each block as it frees it
(`ZeroingHeap` in `firmware/src/main.rs`), so a freed buffer's bytes do not
outlive the free. A `num-bigint-dig` value of eight limbs or fewer is held inline,
not on the heap, and a local one stays in its stack slot like those temporaries.

The root `clippy.toml` restricts direct uses of `Zeroize::zeroize` and
`Zeroizing`. A state object that needs its own wipe uses an `#[expect]` at
the wipe site. A panic halts without unwinding, so a key unsealed at that
point can remain in SRAM. Moving a secret can also leave compiler copies.
Firmware builds secrets in place and passes them by reference where possible.

Reboot to BOOTSEL requires presence and leaves BOOTSEL in control of any
remaining SRAM. `worker::reboot` wipes live key material before handing off.
In the recorded RP2350 A4 test with Secure Boot off, all 520 KiB of main SRAM
read back as zeros. A known pattern written through PICOBOOT read back
correctly, which confirms that the zero read was a measurement. The result
applies to the tested silicon and boot policy. It measures the platform's
clearing behavior. See `PLAT-MEM-001` in
[Platform assumptions](platform-assumptions.md) for the board record.

Firmware-requested resets go through `worker::reboot`. `clippy.toml` refuses `SCB::sys_reset`,
`rom_data::reset_to_usb_boot`, `rom_data::reboot` / `reboot_ns` and
`Watchdog::trigger_reset` anywhere else, so a new path to a reset cannot skip the
wipe without an `#[expect]` that says why. Not covered, and none of it in the
tree today: a watchdog started and left unfed (`Watchdog::start`), a raw write
to the watchdog or power-manager registers through `rp_pac`, an `AIRCR` write
through `SCB::PTR`, a ROM function called through its `ptr()`, and the ROM's
`chain_image`.

## Supply chain & process <span id="TM-SUPPLY-CHAIN"></span>

- `scripts/check.sh` runs `cargo audit`, `cargo deny` and Betterleaks. The <span id="TM-SUPPLY-SCANNERS"></span>
  pre-commit hook scans every staged diff with Betterleaks. It skips formatting,
  build and lint checks only for changes CI classifies as documentation-only.
- Dependencies are pinned in the workspace lockfiles. Firmware Git <span id="TM-SUPPLY-PINNED"></span>
  dependencies come from `embassy-rs`. The emulator has its own `picoem` pin.
- **Advisory exceptions.** `deny.toml` lists exceptions for unmaintained or <span id="TM-SUPPLY-ADVISORIES"></span>
  deprecated dependencies. The firmware uses `rsk-rsa` for RSA private-key
  operations. The signing and deciphering paths blind the base on each
  operation. See the [constant-time audit](ct-audit.md) for scope and residuals.

## Post-quantum notes <span id="TM-PQC"></span>

FIDO2 credentials support ML-DSA-44 (COSE −48), ML-DSA-65 (−49) and
ML-DSA-87 (−50). `rsk-mldsa` uses hedged signing with 32 fresh DRBG bytes per
signature and checks the implementation against NIST ACVP vectors. The
constant-time analysis and stack measurements have their own scope. See the
[constant-time audit](ct-audit.md) and [image testing](testing.md#the-image-itself----image).

The vendor MSE channel uses ML-KEM-768 alongside P-256 when the client
supplies an encapsulation key. The standard CTAP PIN/UV protocols use their
own key agreement. See the [MSE protocol](protocol.md#91-the-mse-channel-0x41--0x01).

## PIV issuer trust <span id="TM-PIV-ISSUER"></span>

The management key authorizes independent replacement of the attestation
signer and issuer certificate. A default management key effectively grants
that authority to the host. Even a previously secured device returns to the
default management key after PIV reset. Reset leaves F9 usable for newly
generated user keys. An issuer can therefore link the same device across
owners. Revoke its enrollment or replace it before reuse.

F9 uses the same at-rest seal as other PIV keys. Imported private material
crosses the host and Non-secure transport in plaintext. Anyone retaining a
copy can issue statements outside the card. Prefer generating F9 on-card
and binding its public key during controlled enrollment. The applet only
attests generated user keys and offers no general signing or private-key
export for F9. Its public certificate can be changed independently. A
statement may fail verification between the two provisioning operations.

The card checks the issuer's encoding without establishing trust, checking
revocation or enforcing a match. Validate the chain to an enrolled root,
issuer identity, time, CA constraints, key usage and the expected slot key
and policies. A self-signed RS-Key issuer and a corporate issuer both lack
Yubico factory provenance. The compatible OIDs convey no such trust.
See [PIV enrollment](guides/piv.md#attestation).

## Reporting <span id="TM-REPORTING"></span>

RS-Key is an experimental hobby project. Report security issues privately
to the maintainer using the [security policy](https://github.com/TheMaxMur/RS-Key/blob/main/SECURITY.md).
Keep the details out of public issues.
