// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Owner actions on the trusted display. No authorization survives a single write.

use super::*;
pub use crate::keygen::default_pin_policy;
use rsk_x509::{Signature, Spki};

pub enum Action<'a> {
    Generate {
        algo: u8,
        pin: u8,
        touch: u8,
        replace: bool,
        rsa: Option<&'a RsaKey>,
    },
    Delete,
    DeleteCertificate,
    SelfSign,
}

pub fn rsa_bits(algo: u8) -> Option<usize> {
    keygen::rsa_size_from_algo(algo)
        .filter(|n| *n >= 256)
        .map(|size| size * 8)
}

pub fn protected<S: Storage>(fs: &mut Fs<S>) -> Result<bool, Sw> {
    try_mgm_is_protected(fs)
}

/// Only the factory management key may be enrolled locally without prior escrow.
pub fn can_enroll<S: Storage>(dev: &Device, fs: &mut Fs<S>) -> Result<bool, Sw> {
    let mut mgm = mgm_read(dev, fs)?;
    let factory = ct_eq(mgm.key(), &DEFAULT_MGM);
    mgm.wipe();
    Ok(factory || protected(fs)?)
}

fn check(sw: Sw) -> Result<(), Sw> {
    if sw.is_ok() { Ok(()) } else { Err(sw) }
}

pub fn apply<S: Storage>(
    dev: &Device,
    fs: &mut Fs<S>,
    rng: &mut dyn Rng,
    slot: u8,
    pin: &[u8; 8],
    action: Action<'_>,
) -> Result<(), Sw> {
    if !is_key(slot) {
        return Err(Sw::INCORRECT_P1P2);
    }
    if fs.storage_state() != rsk_fs::storage::StorageState::Ready || !protected(fs)? {
        return Err(Sw::SECURITY_STATUS_NOT_SATISFIED);
    }
    check(verify_reference(dev, fs, PinRef::Pin, pin))?;
    // Honour the same PIN-readable escrow as GET DATA, including an unreadable 9B.
    mgm_read(dev, fs)?.wipe();
    let cert = cert_fid_for_slot(slot).ok_or(Sw::INCORRECT_P1P2)?;
    let has_cert = fs.try_has_data(cert).map_err(|_| Sw::MEMORY_FAILURE)?;
    let present = fs
        .try_has_key(key_fid(slot))
        .map_err(|_| Sw::MEMORY_FAILURE)?;
    match action {
        Action::DeleteCertificate if has_cert => {
            fs.force_delete(cert).map_err(|_| Sw::MEMORY_FAILURE)
        }
        Action::Delete if present && !has_cert => {
            fs.delete_key(key_fid(slot))
                .map_err(|_| Sw::MEMORY_FAILURE)?;
            keygen::drop_slot_meta(fs, slot)
        }
        Action::Generate {
            algo,
            pin,
            touch,
            replace,
            rsa,
        } if present == replace && !has_cert => {
            let req = keygen::GenReq {
                algo,
                pin_policy: Some(pin),
                touch_policy: Some(touch),
            };
            let pol = keygen::resolved_policies(slot, Some(pin), Some(touch))?;
            let mut out = [0; MAX_RSA_PUBDO];
            let mut res = ResBuf::new(&mut out);
            if let Some(key) = rsa {
                if algo == ALGO_RSA1024 || keygen::rsa_algo_from_size(key.size()) != Some(algo) {
                    return Err(Sw::WRONG_DATA);
                }
                check(keygen::finish_rsa(
                    dev, fs, rng, slot, algo, pol, key, &mut res,
                ))
            } else {
                check(keygen::generate_ec(dev, fs, rng, slot, &req, &mut res))
            }
        }
        Action::SelfSign if present && !has_cert => self_sign(dev, fs, rng, slot, cert),
        _ => Err(Sw::CONDITIONS_NOT_SATISFIED),
    }
}

pub fn public_key<S: Storage>(
    dev: &Device,
    fs: &mut Fs<S>,
    slot: u8,
    out: &mut [u8],
) -> Result<usize, Sw> {
    if !is_key(slot) {
        return Err(Sw::INCORRECT_P1P2);
    }
    let algo = algorithm(fs, slot)?;
    let mut point = [0; MAX_RSA_BYTES];
    let key = keygen::subject_key(dev, fs, slot, algo, &mut point)?;
    rsk_x509::public_key_der(&key, out).map_err(|_| Sw::WRONG_LENGTH)
}

fn algorithm<S: Storage>(fs: &mut Fs<S>, slot: u8) -> Result<u8, Sw> {
    let mut meta = [0; 4];
    let len = fs
        .try_meta_find(key_fid(slot).get(), &mut meta)
        .map_err(|_| Sw::MEMORY_FAILURE)?
        .ok_or(Sw::REFERENCE_NOT_FOUND)?;
    if len < 3 {
        return Err(Sw::WRONG_DATA);
    }
    Ok(meta[0])
}

#[inline(never)]
fn self_sign<S: Storage>(
    dev: &Device,
    fs: &mut Fs<S>,
    rng: &mut dyn Rng,
    slot: u8,
    cert: u16,
) -> Result<(), Sw> {
    let algo = algorithm(fs, slot)?;
    let fid = key_fid(slot);
    let mut der = [0; rsk_x509::MAX_CERT];
    let (label, n) = x509::slot_label(false, slot);
    let cn = label.get(..n).ok_or(Sw::EXEC_ERROR)?;
    let mut serial = [0; 20];
    rng.fill(&mut serial);
    serial[0] = (serial[0] & 0x7f) | 0x40;
    let len = if let Some(size) = keygen::rsa_size_from_algo(algo) {
        if algo == ALGO_RSA1024 {
            return Err(Sw::WRONG_DATA);
        }
        let mut modulus = [0; MAX_RSA_BYTES];
        let n = seal::load_rsa_modulus(dev, fs, fid, &mut modulus)?;
        if n != size {
            return Err(Sw::WRONG_DATA);
        }
        let spki = Spki::Rsa {
            n: modulus.get(..n).ok_or(Sw::WRONG_LENGTH)?,
            e: RSA_PUB_EXP_BE,
        };
        rsk_x509::self_signed_leaf(
            cn,
            spki,
            Signature::RsaSha256,
            &serial,
            |tbs, out| {
                let key = seal::load_rsa_crt(dev, fs, fid)?;
                let di = attestation::sha256_digest_info(&rsk_crypto::sha256(tbs));
                rsk_rsa::pkcs1v15::rsa_sign_crt(&key, &di, &mut RsaRng(rng), out).map_err(rsa_sw)
            },
            &mut der,
        )?
    } else {
        let key = seal::load_ec_key(dev, fs, fid)?;
        let curve = key.curve();
        if keygen::curve_for_algo(algo) != Some(curve) || algo == ALGO_X25519 {
            return Err(Sw::WRONG_DATA);
        }
        let mut pt = [0; rsk_ec::MAX_EC_POINT];
        let n = key.public_point(&mut pt).map_err(ec_sw)?;
        let point = pt.get(..n).ok_or(Sw::WRONG_LENGTH)?;
        if algo == ALGO_ED25519 {
            let spki = Spki::Rfc8410 { curve, point };
            rsk_x509::self_signed_leaf(
                cn,
                spki,
                Signature::Ed25519,
                &serial,
                |tbs, out| key.sign(tbs, out).map_err(ec_sw),
                &mut der,
            )?
        } else {
            let c = rsk_x509::Cert {
                subject_cn: cn,
                issuer_cn: cn,
                spki: Spki::Ec { curve, point },
                sha384: algo == ALGO_ECCP384,
                ca_pathlen: None,
                extra: &[],
            };
            rsk_x509::build(&c, &key, rng, &mut der).map_err(|e| e.sw(ec_sw))?
        }
    };
    let mut object = [0; CERT_OBJECT_CAPACITY];
    let n = wrap_cert_object(der.get(..len).ok_or(Sw::WRONG_LENGTH)?, &mut object);
    fs.put(cert, object.get(..n).ok_or(Sw::WRONG_LENGTH)?)
        .map_err(|_| Sw::MEMORY_FAILURE)
}

// Tag 70 and its longest length take four bytes, the 71 and FE trailers five.
const CERT_OBJECT_CAPACITY: usize = rsk_x509::MAX_CERT + 9;

/// Copy the certificate as stored, without the PIV TLV envelope.
pub fn certificate<'a, S: Storage>(
    fs: &mut Fs<S>,
    slot: u8,
    out: &'a mut [u8; MAX_OBJECT],
) -> Result<&'a [u8], Sw> {
    let fid = cert_fid_for_slot(slot).ok_or(Sw::INCORRECT_P1P2)?;
    let n = fs
        .try_read(fid, out)
        .map_err(|_| Sw::MEMORY_FAILURE)?
        .ok_or(Sw::REFERENCE_NOT_FOUND)?;
    let obj = out.get(..n).ok_or(Sw::WRONG_LENGTH)?;
    if find_tag(obj, 0x71).is_some_and(|info| info != [0]) {
        return Err(Sw::WRONG_DATA);
    }
    find_tag(obj, 0x70)
        .filter(|v| !v.is_empty())
        .ok_or(Sw::WRONG_DATA)
}

#[cfg(test)]
#[path = "panel_tests.rs"]
mod tests;
