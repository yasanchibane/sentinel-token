# Lock the FIDO seed

<span id="soft-lock--at-rest-seed-lock"></span>With soft-lock on, anyone who plugs in the key needs a separate unlock
secret before they can use FIDO. This includes SSH logins with `-sk` keys.
You'll enter the secret again after **every power cycle**. Other applets,
including OpenPGP and PIV, keep their own access rules.

**Keep the unlock secret separate from the board.** Losing it can force a
[FIDO reset](#lost-the-lock-key). A [seed backup](seed-backup.md) serves
a different purpose. Check that you can still access important accounts
with a second key before enabling the lock.

## Check the lock

Connect one key to a trusted computer and run
[`rsk lock status`](cli.md#running-it).

- `locked: False` means the lock is off. [Set a PIN](#prerequisite-a-fido2-pin)
  before enabling it.
- `locked: True` with `unlocked: False` means FIDO is waiting for the
  [unlock secret](#daily-use--unlock-at-power-up).
- `unlocked: True` means the key can use FIDO until power is removed.

[OTP protection](../otp-fuses.md) and [Secure Boot](../production.md)
address different risks.

![Enabling the lock wraps the seed. Unlocking keeps the key in RAM until power loss. Disabling the lock restores the original device seal.](../images/soft-lock-states.svg)

If `rsk lock status` reports "firmware too old", check `rsk status`.
Soft-lock requires `bcdDevice >= 0x0742`.

## Prerequisite: a FIDO2 PIN

If the key has no FIDO PIN, run `rsk fido set-pin` now. Both `enable`
and `disable` use `authenticatorConfig` with an `acfg` pinUvAuthToken.
The CLI prompts for the PIN when you omit `--pin`. Unlocking uses the
separate secret and requires neither the PIN nor a touch.

## Enable

Use a private terminal on a trusted computer. Decide where to keep
the words before you start. Run this command once for a 24-word key.

```sh
rsk lock enable
```

1. Enter your FIDO PIN. The CLI generates a random 32-byte unlock key
   and shows it **once**. Write down all the words in order.
2. Check your copy before typing `LOCK-SEED`. Confirm on the device.
   The firmware wraps the seed with ChaCha20-Poly1305 and replaces the
   active seed record. [Older records can persist](#honest-caveats).
3. Run `rsk lock status`. Check that `locked` is true and `has_seed` is
   false. [Unlock it](#daily-use--unlock-at-power-up) to test your copy.

For a different format, choose the scheme **instead of** the command
above. `--scheme` controls the output.

| `--scheme` | What it prints | Reconstruct with |
|---|---|---|
| `bip39` (default) | 24 words | the same 24 words |
| `slip39` | Shamir shares (`--threshold`/`--shares`, default 2-of-3) | any *threshold* shares |
| `hex` | 64 hex characters | the same hex |

```sh
rsk lock enable --scheme slip39 --threshold 2 --shares 3
```

`--key-out FILE` also writes the raw key hex to a `0600` file. A test/CI
convenience, not for production: it defeats the point of holding the key only
on paper.

The wrap is over the seed *value*, independent of the at-rest format tag and
of the kbase the plain file was sealed under. So locking and the OTP
re-sealing ([otp-fuses.md](../otp-fuses.md)) stay orthogonal.

## Daily use — unlock at power-up

```sh
rsk lock status            # locked? unlocked this session?
rsk lock unlock            # prompts for the 24 words; seed goes to RAM only
```

`status` prints four flags read straight from the device:

| Flag | Meaning |
|---|---|
| `sealed` | the one-time backup-export window is closed ([seed-backup.md](seed-backup.md)) |
| `has_seed` | a plaintext-sealed seed is on flash (false while locked) |
| `locked` | the wrapped blob is what's stored — an unlock is required |
| `unlocked` | a RAM copy from this power cycle's unlock is live |

The lock re-engages at **every power cycle**: the unlocked seed lives only in
RAM and is zeroized on unplug. While locked with no unlock this session, the
seed loader fails and the firmware errors out of every credential operation:
registration (`makeCredential`) and assertion (`getAssertion`/U2F) alike.
Browsers show a generic failure and `ssh` says the key refused, until you
unlock.

For SLIP-39, run `rsk lock unlock --scheme slip39`. Enter one share
per line and finish with an empty line. For scripts, `--mnemonic`
accepts the BIP-39 words and `--key-hex` accepts 64 hex characters.
Use the prompt on a trusted computer. Shell history and process
lists can expose values passed as arguments.

Unlock needs **no PIN and no touch**. Knowledge of the 256-bit key *is* the
authorization (it is verified by the AEAD decrypt succeeding). A wrong key
fails closed with `unlock failed: 0x… (wrong key?)` and leaves the device
locked. Unlocking a device that isn't locked reports `device is not locked`.

## Disable

```sh
rsk lock disable            # needs an unlocked session + PIN + touch
```

The command prompts for the unlock key if the current session is
locked. It also accepts `--mnemonic` and `--key-hex`. If the unlock fails,
the lock remains in place. After confirmation the firmware seals the seed
under the device root and removes the wrapped copy. Check
`rsk lock status` for `locked: False` before unplugging.

## How it composes with seed backup

The soft-lock and the [seed backup](seed-backup.md) are independent (backup
exports/imports the seed *value*, the lock wraps that same value), but their
ordering matters:

- **Back up *before* you lock.** A mnemonic taken before ENABLE still restores
  the original identity onto a fresh board later.
- **Restore is refused while locked.** `rsk backup restore` (firmware
  `BACKUP_LOAD`) returns "not allowed" on a locked device. A restore next to
  a live wrapped blob would leave two competing seeds. `disable` (or a reset)
  first.
- **Export works once unlocked.** With the seed unlocked this session,
  `rsk backup export` serves the in-RAM copy normally (subject to the
  one-time export window).

## Lost the lock key?

Unrecoverable by design. The way forward is a FIDO factory reset, which
deletes the locked blob and generates a fresh identity (`ykman fido reset`,
which needs the opt-in `VIDPID=Yubikey5` build, or any WebAuthn "reset security
key" UI on the default build). Replug the key first: a screenless build accepts
the reset only within ten seconds of a power-up (see
[fido2.md](fido2.md#factory-reset)). Your
[seed backup](seed-backup.md), if you made one *before* locking, still
restores the old identity afterwards. Without it the old credentials
(`ssh ed25519-sk` keys, U2F registrations) are gone.

## Honest caveats

- The flash log keeps the superseded plaintext-sealed record until natural
  compaction overwrites it. The at-rest guarantee hardens over time after
  ENABLE rather than instantly. (That lingering record is still sealed to the
  device root, so this only matters against an attacker who has also defeated
  the OTP tier; see [threat-model.md](../threat-model.md).)
- The ephemeral ChaCha20-Poly1305 channel protects the unlock key in
  transit. The computer where you type it can still capture it. A compromised
  host can also request FIDO operations while the key is unlocked. Unplug
  the key when you finish.
- The lock protects the FIDO seed only. OpenPGP, PIV, and OATH keys are sealed
  to the chip independently and are *not* gated by it. To gate those, rely on
  their own PINs and on the OTP/secure-boot tier.
