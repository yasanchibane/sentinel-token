<!-- SPDX-License-Identifier: AGPL-3.0-only -->
<!-- Copyright (C) 2026 RS-Key contributors -->

# Set up a backup key

<span id="backup-key--a-primary--backup-pair"></span>Register two keys on each important account while you still have access.
Carry one and store the other separately. Test the backup by signing in
with the primary unplugged.

Start with a service that accepts two security keys. Keep the current
session open, add each key under a different name, then sign in with
each one separately. [`rsk pair`](#set-it-up--rsk-pair) checks that you
have two distinct devices. You still enroll each one on the site.

## Why two independent keys

Each key generates its own seed. If you lose one, you can revoke it
without replacing the survivor. Restoring one seed onto both devices
would let anyone who learns it recover the same deterministic credentials.

A [seed backup](seed-backup.md) cannot restore resident passkeys, PIV
or OpenPGP keys. Register independent credentials for each device
where the service allows it.

## The model

![Primary and backup key redundancy — the primary key (seed A, everyday carry) and the backup key (seed B, stored offsite) are each enrolled as separate credentials at every account (GitHub, Google, …); if the primary is lost you sign in with the backup, so no single lost device locks you out](../images/backup-key-redundancy.svg)

If the primary goes missing, [use the backup to remove it](#if-you-lose-a-key).

## Set it up — `rsk pair`

`rsk pair` walks you through it. It reads each device in turn (touch-free),
confirms they are two *different* physical keys, and prints the checklist:

```sh
rsk pair          # plug in the primary, then the backup, when prompted
```

Then, working down the checklist:

1. **Give each device its own PIN** (in your browser / OS security-key settings).
2. **Decide whether you also need a [seed backup](seed-backup.md).**
   Each device has its own recovery words. Check each copy before
   closing its export window with `rsk backup finalize`.
3. **Register both keys on every important account.** In each service's
   security-key settings, add the primary *and* the backup. Don't stop at the
   accounts you remember. Email and your password manager first, since they
   gate everything else.
4. **Store the backup key somewhere separate** from the primary (a different
   building is ideal, since fire and theft take whatever is in one place).
5. **Test the backup** by signing in with only it, once, before you rely on it.

## Different seeds — on purpose

Fresh keys generate separate seeds on first boot. Avoid running
`rsk backup restore` with the same words on both. Use that command
when [replacing a board](seed-backup.md) and recovering its identity.

> **`rsk pair` can't cryptographically prove the seeds differ.** RS-Key
> credentials are randomized (a fresh key handle per registration), so there is
> no stable seed-derived value to compare between two devices, and the device
> attestation key is per-chip, not per-seed. The wizard confirms two distinct
> physical devices and relies on the self-generated-seed property above. If you
> want to check by hand, `rsk backup export` both and compare the phrases (they
> must differ).

## If you lose a key

1. **Sign in with the surviving key.** It is already enrolled everywhere.
2. **Remove the lost key from each account.** In each service's security-key
   settings, delete the missing authenticator so it can no longer be used.
3. **Get a new key and make it the new backup.** `rsk pair` again with the
   survivor as the primary, then enroll the new one across your accounts.

Revoke the missing key promptly, even if you set a PIN. Some second-factor
logins only require a touch.

## This vs. the seed-backup mnemonic

| | Primary + backup pair | Seed-backup mnemonic |
|---|---|---|
| What it protects | live access, a second key already enrolled | one identity, recoverable later |
| Recover by | grabbing the backup key (no steps) | restoring the phrase onto a new board |
| Secret exposure | none shared, two independent seeds | the seed passes through the host at export |
| Covers passkeys / PIV / OpenPGP | enroll them on each key | no (sealed to the chip) |
| Cost | register both keys everywhere | write the words down, keep them safe |

For both kinds of recovery, register both keys and keep a separate
[seed backup](seed-backup.md) for each.
