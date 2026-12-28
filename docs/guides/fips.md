# FIPS-style profile

<span id="fips-style-profile-fips-profile"></span>Use this profile to test how your deployment handles a restricted
set of FIDO and PIV algorithms. **RS-Key has no FIPS 140-3 validation.**
There is no CMVP certificate, validated module boundary or tested
entropy source.

First [check the current profile](#verifying-a-device-runs-the-profile)
and [review existing credentials](#migrating-a-device-into-the-profile).
The profile is part of the firmware image. To enforce it with
[Secure Boot](../production.md#stage-1--secure-boot), control which images
you sign with the keys the board trusts.

From the firmware checkout, choose one of these builds.

```sh
bash scripts/build.sh --features fips-profile
# or the reproducible Nix target (same flag):
nix build .#firmware-fips
```

Follow [production setup](../production.md) for signing and installation.

## What the profile locks

The flag wires through to two crates only: the FIDO applet
(`rsk-fido/fips-profile`) and the PIV applet (`rsk-piv/fips-profile`). Every
gate below is a compile-time `cfg`, so the restricted path is the *only* path
compiled into the image.

| Area | Default build | `fips-profile` build | Gate |
|---|---|---|---|
| FIDO algorithms | ES256, EdDSA, ES384, ES512, ES256K, (ML-DSA-44/-65/-87) | drops **ES256K** (secp256k1 — never NIST-approved) from both the advertised list and credential negotiation | `getinfo.rs`, `makecredential.rs` |
| FIDO minimum PIN | 4 | **6** (and `setMinPINLength` can only raise it, never lower it), plus trivially guessable PINs refused — a repeated period, a ±1 run, two or fewer distinct code points, or a denylisted keypad shape (the `strong-pin` policy) | `consts.rs`, `clientpin.rs`, `config.rs` |
| Seed backup | one-time export window | **export refused** — non-exportable key material; restore (`BACKUP_LOAD`) still works, so keys may migrate *into* a profile device, never out | `vendor.rs` |
| PIV management key | 3DES or AES | **no new 3DES keys** (SP 800-131A); an existing 3DES key still authenticates so a reflashed device can migrate itself to AES | `piv/lib.rs` |
| PIV RSA | 1024 / 2048 | **no RSA-1024** generation *or* import | `piv/keygen.rs` |

Two things worth reading carefully:

- **ES256K leaves on both sides.** `getInfo`'s `algorithms` list no longer
  carries `-47`, so a relying party never offers it. Even if a client
  asks for `-47` anyway, `makeCredential` maps it to "unsupported" and
  declines. There is no path to a *new* secp256k1 FIDO credential.
- **RSA-1024 is blocked on two independent gates**: the generation template
  parser (`crates/rsk-piv/src/keygen.rs:49-52`) and the separate import path
  (`crates/rsk-piv/src/keygen.rs:671-673`), which does not go through that parser. So neither
  `ykman piv keys generate ... RSA1024` nor importing an external 1024-bit
  key onto a slot succeeds. Both return `6A 80` (incorrect data).

## What deliberately stays

- **Ed25519 / X25519**: approved by FIPS 186-5 (EdDSA) and SP 800-186.
  `ssh ed25519-sk` keeps working, and so do Ed25519/cv25519 OpenPGP keys.
- **NIST P-256 / P-384 / P-521** FIDO and PIV keys. The whole point of the
  profile is to keep these and drop the curve that was never on the list.
- **ML-DSA-44 / ML-DSA-65**: FIPS 204. The post-quantum path is the *point*,
  and the profile does not touch it. (Whether they are *advertised* in
  `getInfo` is the separate `advertise-pqc` flag. Capability is on either
  way; see [build.md](../build.md).)
- **HMAC-SHA-1 in OATH HOTP/TOTP**: RFC 4226 mandates it, and HMAC-SHA-1
  (unlike bare SHA-1 signatures) remains approved.
- **The whole OpenPGP applet, unchanged.** The profile is FIDO + PIV. It
  does not narrow OpenPGP key attributes. If you want only approved curves
  there, that is a card-edit policy choice ([openpgp.md](openpgp.md)), not
  something this flag enforces. State it honestly to anyone relying on the
  profile.
- **Existing credentials still work.** A secp256k1 credential created by a
  default build still asserts after you reflash with the profile. The gate
  is on `makeCredential` (creation), not on `getAssertion` (login). Same
  shape everywhere: an existing 3DES management key still authenticates
  (you can use it to set an AES one), existing RSA-1024 PIV keys still sign
  and decrypt. The profile gates *creation and import*, never your ability
  to keep using what is already on the device.

## Migrating a device into the profile

Because the profile blocks creation but not use, an in-place migration is
mechanical:

```sh
# 1. flash the profile image (signed, per production.md)
# 2. replace any non-approved long-lived keys:
ykman piv access change-management-key --algorithm AES256 --generate --protect
ykman piv keys generate 9a pub.pem            # re-issue any RSA-1024 slots as
                                              # ECC P-256 or RSA-2048, then give
ykman piv certificates generate --subject "CN=me" 9a pub.pem  # the new key its
                                              # own certificate (or import a CA's)
# 3. FIDO: re-register any sites that hold a secp256k1 credential with an
#    ES256 / EdDSA passkey; the old credential keeps working until you do.
```

> **`ykman` needs the opt-in `VIDPID=Yubikey5` build.** It gates on the "Yubico
> YubiKey" reader name, which the default RS-Key build (`0x1209:0xF1D2`) does not
> present. Build that flavor for the `ykman` commands here and under *Verifying*
> below, or drive the device with `rsk` / `rsk-tui` on the default build.

There is no "convert" command. You generate a new approved key and retire
the old one through normal applet flows. The old 3DES/RSA-1024/secp256k1
material lingers only as long as you let it.

## Verifying a device runs the profile

```sh
ykman fido info        # Minimum PIN length: 6
ykman info             # firmware version, applet capabilities
```

1. Look for `Minimum PIN length: 6`. The default build also allows
   an administrator to set this value.
2. Read the `algorithms` array (`0x0A`) in a raw `getInfo` response with
   `fido2-token -I` or python-fido2. Check that ES256K (`-47`) is absent.
   `ykman fido info` reports the AAGUID, options and PIN information,
   but omits that array.
3. Check the image signature and your Secure Boot provisioning records.
   A key trusted to sign both default and profile images can authorize
   either one. Keep the signing policy with the deployment record.

## Why compile-time, not a runtime switch

The [build flag](../build.md) removes the runtime choice. An administrator
cannot disable the restrictions with a configuration command. Changing
them requires another firmware image. With Secure Boot enabled, the
[OTP policy](../otp-fuses.md) determines which signers may supply it.

## Honest limits

- The RP2350 entropy source has no SP 800-90B validation.
- OpenPGP and OATH retain their own policies. Configure those applets
  separately if you need restrictions there.
- The profile cannot check your key rotation, every choice of key size
  or how applications use a key. The [limitations](../limitations.md)
  and [threat model](../threat-model.md) still apply.

## Related

- [build.md](../build.md): all compile-time flags, including the
  `.#firmware-fips` Nix target.
- [production.md](../production.md): signing and the secure-boot fuse
  sequence that seals the profile in place.
- [seed-backup.md](seed-backup.md): the seed export/finalize flow on a
  default build (and why the profile refuses it).
- [piv.md](piv.md), [fido2.md](fido2.md), [openpgp.md](openpgp.md): the
  applets the profile narrows (and the one it leaves alone).
