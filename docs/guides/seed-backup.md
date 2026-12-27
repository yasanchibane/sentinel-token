# Back up the FIDO seed

<span id="seed-backup--bip-39--slip-39"></span>If you lose a board, the backup words let a replacement sign in with
the same non-resident FIDO credentials. These include many security
key registrations used after a password. For SSH, keep the original
`-sk` key files as well. The server still has the matching public key.

**The words cannot restore resident passkeys, OpenPGP keys, PIV keys,
OATH accounts or OTP slots.** For an account that uses a passkey,
[register a second key](backup-key.md) while you can still sign in.

## Check whether export is open

Connect one key and run [`rsk backup status`](cli.md#running-it).
This reads the state without displaying any words.

- **`sealed: False` and `has_seed: True`.** You can [export the seed](#export-once-at-setup).
  Choose BIP-39 for a single list of 24 words or SLIP-39 to split the
  backup across locations.
- **`sealed: True`.** The export window is closed. Keep your existing
  backup. A factory reset creates a different seed and cannot recover
  the old words.
- **`has_seed: False`.** Check [soft-lock](soft-lock.md) before trying
  to export. The wrapped seed may need to be unlocked.

If you already have the words and a replacement board, [check the
destination before restoring](#restore-onto-any-rs-key-board).

## Two ways to stay recoverable

| What you need | What to do before you lose the key |
|---|---|
| Recover the same deterministic credentials | Export the seed, save the words privately and finalize the export |
| Sign in immediately with another device | [Register two independent keys](backup-key.md) at each service, including a passkey on each device |

You can do both. Keep each key's backup words separate.

## Export (once, at setup)

**Use a trusted computer.** It receives the seed even though the channel
is encrypted. On a [trusted display](display.md#backup-and-reset), you
can read the words on the key without sending them to the host. The
`fips-profile` build disables both methods.

The words encode a 32-byte secret. Anyone with the words or enough
shares can recreate the derived credentials. Choose **one** format.
You can repeat the export until you finalize it.

| Backup | Run one command |
| --- | --- |
| 24 words | `rsk backup export --scheme bip39` |
| Three shares, any two needed to restore | `rsk backup export --scheme slip39 --threshold 2 --shares 3` |

Confirm the request on the key. If set, the FIDO PIN and device PIN
are both required. Enter the device PIN on the display. Record the words
on paper and check that you have enough shares before closing the window.

```sh
rsk backup finalize        # seals the export window — typed confirmation
rsk backup status
```

Check for `sealed: True`. After `finalize`, normal firmware commands
refuse export until a factory reset creates a new seed. This blocks later host commands from re-exporting it. It
is not a guarantee against raw-flash rewriting: the open
[legacy-import downgrade](../limitations.md#flash-storage) can remove the
finalized flag while preserving the existing seed. Lost words cannot be
re-exported through the supported interface, so keep enough recovery shares.

Current `rsk` and `rsk-tui` clients include the MSE public key reference
with each export. A clientPIN authorization also authenticates it. A
missing reference or invalid MAC fails without falling back to an older
handshake.

If a previous tool stopped after MSE and left the channel busy, `rsk` clears
that abandoned channel and retries once. Recovery changes no stored seed and
asks for no PIN or touch. If the channel is busy again, close other tools using
the key before retrying.

![Seed-backup export window — a device starts with No seed; first boot or a factory reset provisions a seed and Opens the export window, during which rsk backup export works given touch and the FIDO PIN/UV; rsk backup finalize moves it to Finalized, where export is refused; a factory reset regenerates a new seed and reopens a fresh window](../images/seed-backup-window.svg)

## Restore (onto any RS-Key board)

**Restore replaces the destination seed.** Disconnect the original key
and use a fresh board. If you have already registered the destination
with a service, stop and arrange another way to sign in there first.

```sh
rsk backup restore --scheme bip39          # prompts for the 24 words
# or: --scheme slip39                      # prompts for ≥ threshold shares
```

Confirm with a touch and enter the PIN if set. The destination seals the
seed under its own device root. Both boards can now answer for the
same derived credentials. Treat both as active until you revoke them.

Test a second-factor login with the original unplugged, or use one of
your saved `~/.ssh/id_*_sk` files. Register resident passkeys again.

## The TUI

`rsk-tui` has the same export/restore/finalize flows interactively (BIP-39
only; SLIP-39 stays in the CLI), with the seed phrase revealed on-screen and
zeroized after.

## Mechanics (for the curious)

The seed crosses USB only inside an ephemeral encrypted channel: P-256 ECDH →
HKDF-SHA256 → ChaCha20-Poly1305, fresh nonce per message. The mnemonic
encodings are entirely host-side. BIP-39 (24 words) and SLIP-39 (Shamir
T-of-N) both encode the same raw 32 bytes, so either reconstructs the seed.
The setup-window flag lives with the seed's lifecycle: cleared when a seed is
generated (first boot, factory reset), set by `finalize`.
