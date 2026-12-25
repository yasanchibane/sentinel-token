# OATH — TOTP / HOTP codes

RS-Key stores up to **255 accounts** and computes 6/8-digit TOTP and HOTP
codes on the card. Yubico's YKOATH protocol runs over CCID. After enrollment
the HMAC secret stays on the chip. Only the digits come back.

**Use the [`VIDPID=Yubikey5` build](../build.md) for Yubico clients.**
Both `ykman oath` and the **Yubico Authenticator** desktop/mobile app over
USB look for a `Yubico YubiKey` reader. They cannot see the default
`RS-Key Security Key` (VID:PID `0x1209:0xF1D2`). Use those clients for
OATH operations. There is no `rsk oath` subcommand.

On Linux this needs `pcscd` running plus the polkit rule from
[linux.md](../linux.md); if you also use `gpg`, the `disable-ccid` line there
keeps `scdaemon` from grabbing the reader and locking `ykman` out.

```sh
ykman oath info        # applet version + whether an access password is set
```

## Add accounts

```sh
# Interactive: paste the base32 secret when prompted.
ykman oath accounts add github --issuer GitHub

# Straight from an otpauth:// URI (everything — secret, issuer, digits,
# algorithm, period — is parsed out of the URI):
ykman oath accounts uri 'otpauth://totp/GitHub:me@example.com?secret=BASE32SECRET&issuer=GitHub'
```

The account name shown in lists is `issuer:account` (here `GitHub:me@example.com`).
Most sites hand you the secret two ways at enrollment: a QR code and a
"can't scan it?" base32 string. Either works:

- **base32 string** → `accounts add` (or `accounts uri` if they give the full
  `otpauth://` link).
- **QR code on screen** → `ykman oath accounts uri --` reads it from the
  primary display, or the **Yubico Authenticator** GUI has a *Scan QR code*
  button that grabs whatever QR is visible.

Options that matter:

| Option | Effect | Default |
|---|---|---|
| `--touch` | computing this account's code needs a button press | off |
| `--oath-type {TOTP,HOTP}` | counter-based vs time-based | `TOTP` |
| `--algorithm {SHA1,SHA256,SHA512}` | HMAC hash | `SHA1` |
| `--digits {6,7,8}` | code length | `6` |
| `--period N` | TOTP step in seconds | `30` |
| `--counter N` | HOTP starting counter | `0` |
| `--force` | overwrite an existing account of the same name without asking | — |

All three hashes are implemented on-card (SHA-1/256/512); RFC 6238/4226 test
vectors for each pass in `crates/rsk-oath`. Adding a name that already exists
**overwrites** the old secret in place (`--force` skips the prompt). There is
one credential per name.

## Get codes

```sh
ykman oath accounts code            # every TOTP account at once
ykman oath accounts code github     # one account by name substring
```

With no account name, `code` runs CALCULATE ALL. It shows a placeholder
for two kinds of account.

- **Touch required.** Request the account by name
  (`ykman oath accounts code github`) and press the button. A bulk
  request never releases the code.
- **HOTP.** Request the account by name to advance its counter once.
  A bulk request leaves the counter unchanged.

The **Yubico Authenticator** GUI shows all TOTP codes live and re-derives them
each period. Touch and HOTP entries get a tap-to-reveal button instead.

For only-increasing accounts, a bulk read persists the challenge marks before
returning codes. A flash read failure refuses the command with `6581` and no
codes; marks already saved for earlier accounts stay advanced.

## Touch-required accounts

```sh
ykman oath accounts add aws --issuer AWS --touch
# existing account → re-add with --touch --force, or toggle it in the GUI
```

With `--touch`, the firmware refuses to compute that account's code until the
BOOTSEL button is pressed; a timeout or a declined press returns "security
status not satisfied" and **nothing is computed**. For HOTP this gate sits
*before* the counter advances, so a denied touch burns no counter. A refused
press leaves the account exactly where it was. The button is the same physical
press used by FIDO and OpenPGP UIF; only one prompt is outstanding at a time.

## Accounts that only go forward

YKOATH's *only increasing* property is independent of touch. As on a
YubiKey, each enrolled TOTP account with this property records the highest
challenge served. It refuses equal or lower challenges. Someone with brief
physical access cannot retrieve past windows by winding the clock back.
If they retrieve a future code, the next legitimate request fails.

**Clock changes.** A bad NTP correction, a VM with the wrong timezone or a
dual-boot machine using a local-time RTC can move time backwards. Wait for
the clock to pass the recorded value or re-add the account to clear it.
Only accounts enrolled with this property are affected. `ykman` does not
expose it today. Check your client's enrollment options.

## The OATH access password

By default the credential list and codes are readable by anything that can
reach the CCID interface. An optional access password gates the applet:

```sh
ykman oath access change            # set or change the password
ykman oath access remember          # cache it for this host (keyring)
ykman oath access forget            # drop the cached password
```

### Session authentication

`ykman` derives an HMAC key on the host using PBKDF2 with the device serial
as salt. Selecting the applet issues a random challenge. The host must
return `HMAC(key, challenge)` before the card accepts account commands.
The card proves it holds the same key by answering the host's challenge.
The full-length, constant-time comparison prevents byte-by-byte guessing
with partial responses.

As on a YubiKey, authentication lasts until you select another application,
reset the card or unplug the key. Reselecting OATH keeps the session open.

An existing empty access-code or OTP-PIN record keeps its authentication
gate closed. It cannot open the password safe or authorize a replacement PIN.
An access-code record without secret key material cannot validate a session.

### What the password protects

The password controls listing accounts and computing codes over CCID.
Per-account `--touch` works independently. You can use either, both or
neither.

At rest, AES-256-GCM seals each credential record (name, secret and HOTP
counter) and the password validation key separately under `kbase`. Older
accounts are re-sealed on the next boot. As with PIV slot keys, using the
device key lets the firmware compute codes without another storage unlock.
After the OTP master key burn, a flash dump alone cannot recover the secrets
([threat-model.md](../threat-model.md)). Use the access password and
`--touch` to restrict callers that can use the firmware on this chip.

> **A forgotten password cannot be recovered.** The only way back is
> `ykman oath reset`, which erases every account.

### The OTP PIN and the password safe

The `nitropy` password-safe extension lets you store a login, a password
and a note with each credential. A TOTP code expires. The stored password
remains usable.

**Set an OTP PIN or an access password before storing passwords.** With
neither set, any CCID client can read the safe and list credentials. This
is the same default as on a YubiKey.

Set the PIN with `nitropy nk3 secrets set-pin`. Without an access password,
the card requires a touch. If you have an access password, an authenticated
OATH session can set the PIN without a touch.

Once set, the OTP PIN is required for `GET CREDENTIAL` and `VERIFY CODE`
on each new connection and after every re-select. Setting an access
password later keeps the PIN. The password opens the applet and the PIN
opens the safe. The PIN alone grants no other access.

A wrong PIN closes the safe immediately, even in a previously authorized
session. Verification with a wrong PIN and a PIN change with a wrong old
PIN each cost one retry. Three failed guesses lock the card. A malformed
request leaves the retry counter and session unchanged.

## Manage

```sh
ykman oath accounts list                       # account names (extended list also flags which need touch)
ykman oath accounts list -P                    # include the period column
ykman oath accounts rename github GitHub:work  # current name → new name
ykman oath accounts delete github              # remove one account
ykman oath reset                               # wipe the OATH applet only
```

`rename` rewrites the name in place and keeps the same secret and counter;
renaming to a name that already exists is rejected. `delete` of an unknown name
is a no-op error. `reset` clears all accounts, the access password, and the OTP
password-PIN. Nothing outside OATH is affected (FIDO/PIV/OpenPGP survive). To
wipe the whole key instead, see `rsk offboard`.

## Upgrading an existing key

From `0x0BA8`, HOTP advances a separately encrypted counter in the mirrored
journal instead of rewriting the credential. Existing counters migrate on
their next use; rename preserves the current counter, while replacing or
deleting an account starts a new owner. OATH PIN retries use the same journal.
After migration, earlier v2 firmware refuses the store. Reinstall this build or
later to resume it without resetting accounts.

## Notes

- The [device key seals each record](#what-the-password-protects) in flash.
  The card computes codes locally. After `add`, the secret never returns
  to the host.
- OATH accounts are **not** covered by the [seed backup](seed-backup.md) and
  do not come back on a [backup key](backup-key.md): they are sealed to *this*
  chip, not derived from the FIDO seed. Keep your `otpauth://` URIs/QRs
  somewhere safe, or re-enroll on loss. The device cannot export a secret once
  it is stored.
- HOTP counters are persisted across reboots and continue from where they were.
  Touch-required HOTP accounts only advance the counter *after* the touch, so
  there are no drive-by increments. The advance is written before the code is
  sent: if the store refuses the write, the command fails and no code leaves the
  device, so the same code is never handed out twice.
- Enrollment is checked before anything is written, the way a YubiKey checks it:
  the secret is 14–64 bytes, the name 1–64, the code 6/7/8 digits, the hash one
  of SHA1/SHA256/SHA512. A client that sends anything else gets `6A80` and
  **nothing is stored** — in particular, a rejected `add` over an existing
  account leaves that account working instead of replacing it with one that can
  never produce a code. `ykman` and Yubico Authenticator stay inside these
  bounds, and zero-pad a secret shorter than 14 bytes before sending it; that
  changes no code, because HMAC pads its key with zeros anyway.
- OATH interop (add → list → calculate → delete, plus TOTP crypto-verified
  against RFC vectors, via both `ykman oath` and Yubico Authenticator) is
  tracked in the [OATH interop results](https://github.com/TheMaxMur/RS-Key/blob/main/assurance/reports/interop.md#oath--otp).

## Troubleshooting

- **`ykman` finds no reader / "Failed to connect":** on Linux this is almost
  always `scdaemon` holding the CCID interface after a `gpg` call. Apply the
  `disable-ccid` line from [linux.md](../linux.md) and run
  `gpgconf --kill scdaemon`, then retry.
- **Adding an account fails with `6A80` ("incorrect parameters in the command
  data"):** the client sent something the enrollment rules above refuse, most
  often a secret shorter than 14 bytes that it did not pad. A 16-character
  base32 secret, which many sites hand out, is 10 bytes, and a YubiKey refuses
  it the same way. Use a client that pads (`ykman` does), or pad a 16-character
  secret yourself: remove the spaces and append `AAAAAAA`. That is the same key
  zero-padded to 14 bytes, so the codes do not change. A client that sends the
  touch property as `78 01 02` instead of the bare `78 02` pair gets the same
  error.
- **Codes are rejected by the site:** TOTP depends on the host clock. The card
  has no battery-backed time and trusts the timestamp `ykman`/the GUI sends.
  Fix the host's clock (NTP) and re-read. For HOTP, a code is rejected once the
  server counter has moved past yours; resync on the server side.
- **"Touch" account prints nothing under `accounts code`:** that's expected.
  Bulk read skips touch accounts. Name the account so the firmware prompts for
  the press.
- **Forgot the access password:** there is no unlock; `ykman oath reset` is the
  only way out, and it deletes every account.

## Firmware and storage notes

### HOTP counter updates

Build `0x0B55` reduces repeated storage checks during HOTP updates. Existing
accounts and counters need no reset or migration; each counter advance still
becomes durable before its code is returned.

Build `0x0B66` also reduces shared-backend cleanup work during HOTP advances
and PIN updates. It skips historical bodies of published files during the
read-only orphan walk, while authenticating every published value before
cleanup or garbage collection. Both durable publications remain required.

Build `0x0B70` replaces the closing history replay with a fresh check of both
complete banks against the exact expected append. HOTP still returns its code
only after both publications are durable; payload authentication, erased-tail
checks and power-loss recovery retain their existing contracts.

Build `0x0B83` reduces repeated directory HMAC setup during HOTP's storage update.
All payload checks and durable publications remain; existing accounts need no
migration or reset.

Build `0x0BB0` combines counter header and value programming to shorten HOTP
updates. Both copies remain durable before a code is returned; the `0x0BA8`
format and existing accounts need no further migration.
