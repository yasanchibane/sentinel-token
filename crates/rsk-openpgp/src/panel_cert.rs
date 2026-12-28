// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! OpenPGP v4 public packets and bindings for the three card roles.
use super::*;
use rsk_sdk::{Apdu, UserPresence, tlv::find_tag};

pub const CERT_MAX: usize = crate::files::MAX_DO_BYTES;
pub const PUBLIC_MAX: usize = rsk_rsa::MAX_RSA_PUBDO + 32;
const SHA256: u8 = 8;
const SHA384: u8 = 9;

#[derive(Clone, Copy)]
#[repr(u8)]
enum PacketHeader {
    Signature = 0xc2,
    PublicKey = 0xc6,
    UserId = 0xcd,
    PublicSubkey = 0xce,
}

const TWO_OCTET_LENGTH: usize = 192;

struct Writer<'a> {
    out: &'a mut [u8],
    len: usize,
}
impl<'a> Writer<'a> {
    fn new(out: &'a mut [u8]) -> Self {
        Self { out, len: 0 }
    }
    fn put(&mut self, bytes: &[u8]) -> Result<(), Sw> {
        let end = self.len.saturating_add(bytes.len());
        self.out
            .get_mut(self.len..end)
            .ok_or(Sw::WRONG_LENGTH)?
            .copy_from_slice(bytes);
        self.len = end;
        Ok(())
    }
    fn bytes(&self) -> Result<&[u8], Sw> {
        self.out.get(..self.len).ok_or(Sw::WRONG_LENGTH)
    }
    fn short(&mut self, n: usize) -> Result<(), Sw> {
        self.put(
            &u16::try_from(n)
                .map_err(|_| Sw::WRONG_LENGTH)?
                .to_be_bytes(),
        )
    }
    fn mpi(&mut self, data: &[u8]) -> Result<(), Sw> {
        let i = data.iter().position(|v| *v != 0).ok_or(Sw::WRONG_DATA)?;
        let value = data.get(i..).ok_or(Sw::WRONG_LENGTH)?;
        self.short(
            value.len() * 8 - value.first().ok_or(Sw::WRONG_DATA)?.leading_zeros() as usize,
        )?;
        self.put(value)
    }
    fn packet(&mut self, header: PacketHeader, body: &[u8]) -> Result<(), Sw> {
        self.put(&[header as u8])?;
        if body.len() < TWO_OCTET_LENGTH {
            self.put(&[u8::try_from(body.len()).map_err(|_| Sw::WRONG_LENGTH)?])?
        } else {
            self.short(0xc000 + body.len() - TWO_OCTET_LENGTH)?
        }
        self.put(body)
    }
    fn prefix(&mut self, key: &[u8]) -> Result<(), Sw> {
        self.put(&[0x99])?;
        self.short(key.len())?;
        self.put(key)
    }
}

fn read<'a, S: Storage>(fs: &mut Fs<S>, fid: u16, buf: &'a mut [u8]) -> Result<&'a [u8], Sw> {
    let n = fs
        .try_read(fid, buf)
        .map_err(|_| Sw::MEMORY_FAILURE)?
        .ok_or(Sw::REFERENCE_NOT_FOUND)?;
    buf.get(..n).ok_or(Sw::WRONG_LENGTH)
}

pub fn public_key<S: Storage>(fs: &mut Fs<S>, role: Role, out: &mut [u8]) -> Result<usize, Sw> {
    let mut time = [0; 4];
    if read(fs, role.timestamp(), &mut time)?.len() != 4 {
        return Err(Sw::WRONG_DATA);
    }
    let mut attr = [0; 16];
    let (algo, oid) = keypairgen::read_advertised_algo(fs, role.key(), &mut attr)?
        .split_first()
        .ok_or(Sw::WRONG_DATA)?;
    let mut raw = [0; rsk_rsa::MAX_RSA_PUBDO];
    let key =
        find_tag(read(fs, slot_pub_fid(role.key()), &mut raw)?, 0x7f49).ok_or(Sw::WRONG_DATA)?;
    let mut w = Writer::new(out);
    w.put(&[4])?;
    w.put(&time)?;
    w.put(&[*algo])?;
    if *algo == ALGO_RSA {
        w.mpi(find_tag(key, 0x81).ok_or(Sw::WRONG_DATA)?)?;
        w.mpi(find_tag(key, 0x82).ok_or(Sw::WRONG_DATA)?)?;
    } else {
        let point = find_tag(key, 0x86).ok_or(Sw::WRONG_DATA)?;
        w.put(&[u8::try_from(oid.len()).map_err(|_| Sw::WRONG_LENGTH)?])?;
        w.put(oid)?;
        if point.len() == 32 {
            // The legacy Curve25519 and EdDSA MPIs include the native-point prefix.
            w.short(263)?;
            w.put(&[0x40])?;
            w.put(point)?;
        } else if matches!(point.len(), 65 | 97) && point.first() == Some(&4) {
            w.mpi(point)?;
        } else {
            return Err(Sw::WRONG_DATA);
        }
        if *algo == ALGO_ECDH {
            w.put(if point.len() == 97 {
                &[3, 1, SHA384, 8]
            } else {
                &[3, 1, SHA256, 7]
            })?;
        }
    }
    Ok(w.len)
}

fn digest(key: &[u8]) -> Result<[u8; 20], Sw> {
    let mut tmp = [0; FINGERPRINT_CAPACITY];
    let mut w = Writer::new(&mut tmp);
    w.prefix(key)?;
    Ok(rsk_crypto::sha1(w.bytes()?))
}

pub(super) fn fingerprint<S: Storage>(fs: &mut Fs<S>, role: Role) -> Result<[u8; 20], Sw> {
    let mut body = [0; PUBLIC_MAX];
    let n = public_key(fs, role, &mut body)?;
    digest(body.get(..n).ok_or(Sw::WRONG_LENGTH)?)
}

fn checked<'a, S: Storage>(fs: &mut Fs<S>, role: Role, buf: &'a mut [u8]) -> Result<&'a [u8], Sw> {
    if !fs.try_has_key(role.key()).map_err(|_| Sw::MEMORY_FAILURE)?
        || origin::of(fs, role.key()) != origin::ORIGIN_GENERATED
    {
        return Err(Sw::CONDITIONS_NOT_SATISFIED);
    }
    let n = public_key(fs, role, buf)?;
    let key = buf.get(..n).ok_or(Sw::WRONG_LENGTH)?;
    if read(fs, role.fingerprint(), &mut [0; 20])? != digest(key)? {
        return Err(Sw::WRONG_DATA);
    }
    Ok(key)
}

struct Signer<'a, S: Storage> {
    card: Local<'a, S>,
    pw1: &'a [u8],
    presence: &'a mut dyn UserPresence,
    primary: &'a [u8],
    hash: u8,
}

impl<S: Storage> Signer<'_, S> {
    fn bind(&mut self, role: Role, target: &[u8], out: &mut Writer<'_>) -> Result<(), Sw> {
        let (kind, flags) = match role {
            Role::Sign => (0x13, 3),
            Role::Decrypt => (0x18, 12),
            Role::Authenticate => (0x18, 32),
        };
        let algo = *self.primary.get(5).ok_or(Sw::WRONG_DATA)?;
        let fp = digest(self.primary)?;
        let mut stamp = self.primary.get(1..5).ok_or(Sw::WRONG_LENGTH)?;
        let mut payload = [0; BINDING_CAPACITY];
        let mut w = Writer::new(&mut payload);
        w.prefix(self.primary)?;
        if role == Role::Sign {
            w.put(&[0xb4])?;
            w.put(
                &u32::try_from(target.len())
                    .map_err(|_| Sw::WRONG_LENGTH)?
                    .to_be_bytes(),
            )?;
            w.put(target)?;
        } else {
            stamp = stamp.max(target.get(1..5).ok_or(Sw::WRONG_LENGTH)?);
            w.prefix(target)?;
        }
        let mut header = [
            4, kind, algo, self.hash, 0, 9, 5, 2, 0, 0, 0, 0, 2, 27, flags,
        ];
        header
            .get_mut(8..12)
            .ok_or(Sw::WRONG_LENGTH)?
            .copy_from_slice(stamp);
        w.put(&header)?;
        w.put(&[4, 0xff, 0, 0, 0, 15])?;
        let mut hash = [0; 48];
        let hashed = if self.hash == SHA384 {
            hash = rsk_crypto::sha384(w.bytes()?);
            hash.as_slice()
        } else {
            let h = hash.get_mut(..32).ok_or(Sw::WRONG_LENGTH)?;
            h.copy_from_slice(&rsk_crypto::sha256(w.bytes()?));
            &*h
        };
        let mut rsa = [0; 51];
        let data = if algo == ALGO_RSA {
            let mut info = Writer::new(&mut rsa);
            info.put(&[
                0x30, 0x31, 0x30, 0x0d, 6, 9, 0x60, 0x86, 0x48, 1, 0x65, 3, 4, 2, 1, 5, 0, 4, 0x20,
            ])?;
            info.put(hashed)?;
            rsa.as_slice()
        } else {
            hashed
        };
        let apdu = Apdu {
            cla: 0,
            ins: 0x2a,
            p1: 0x9e,
            p2: 0x9a,
            nc: data.len(),
            ne: 0,
            data,
            extended: false,
        };
        let c = &mut self.card;
        let mut sess = login(c.dev, c.fs, c.rng, PW1_MODE81, self.pw1)?;
        let mut raw = [0; 512];
        let (n, sw) = crate::pso::pso(
            c.dev,
            c.fs,
            &mut sess,
            c.rng,
            self.presence,
            &apdu,
            &mut raw,
        );
        check(sw)?;
        let signature = raw.get(..n).ok_or(Sw::WRONG_LENGTH)?;
        let mut tmp = [0; PUBLIC_MAX];
        let mut s = Writer::new(&mut tmp);
        s.put(&header)?;
        s.put(&[0, 10, 9, 16])?;
        s.put(fp.get(12..).ok_or(Sw::WRONG_LENGTH)?)?;
        s.put(hashed.get(..2).ok_or(Sw::WRONG_LENGTH)?)?;
        if algo == ALGO_RSA {
            s.mpi(signature)?
        } else {
            let (r, sig_s) = signature.split_at_checked(n / 2).ok_or(Sw::WRONG_LENGTH)?;
            s.mpi(r)?;
            s.mpi(sig_s)?;
        }
        out.packet(PacketHeader::Signature, s.bytes()?)
    }
}

// The v4 fingerprint input starts with 0x99 and a two-byte packet length.
const FINGERPRINT_CAPACITY: usize = PUBLIC_MAX + 3;
// A binding covers the primary key and a subkey, their prefixes and the signature metadata.
const BINDING_CAPACITY: usize = PUBLIC_MAX * 2 + 64;

// Reserve both MPI lengths for EC signatures and the widest possible RSA
// signature for the selected modulus. Reject oversized sets before any PSO.
fn signature_size(primary: &[u8]) -> Result<(u8, usize), Sw> {
    let (hash, mpis) = match primary.get(5).copied() {
        Some(ALGO_RSA) => {
            let pair = primary.get(6..8).ok_or(Sw::WRONG_DATA)?;
            let bits = u16::from_be_bytes(pair.try_into().map_err(|_| Sw::WRONG_DATA)?);
            (SHA256, 2 + usize::from(bits).div_ceil(8))
        }
        Some(ALGO_ECDSA)
            if primary.get(7..).is_some_and(|tail| {
                dobj::ATTR_P384R1
                    .get(2..)
                    .is_some_and(|oid| tail.starts_with(oid))
            }) =>
        {
            (SHA384, 2 * (2 + 48))
        }
        Some(ALGO_EDDSA | ALGO_ECDSA) => (SHA256, 2 * (2 + 32)),
        _ => return Err(Sw::WRONG_DATA),
    };
    // Hashed header, issuer subpacket with length, two digest octets.
    Ok((hash, 15 + 12 + 2 + mpis))
}

fn check_capacity(bodies: [&[u8]; 4], signature: usize) -> Result<(), Sw> {
    let packet_size = |n: usize| n + if n < TWO_OCTET_LENGTH { 2 } else { 3 };
    let size =
        bodies.iter().map(|b| packet_size(b.len())).sum::<usize>() + 3 * packet_size(signature);
    if size > CERT_MAX {
        return Err(Sw::WRONG_LENGTH);
    }
    Ok(())
}

/// Write one transferable public certificate to the first cardholder DO.
/// Each binding uses the ordinary signing path, including UIF and the counter.
pub fn certificate<S: Storage>(
    dev: &Device,
    fs: &mut Fs<S>,
    rng: &mut dyn Rng,
    admin: &[u8],
    user: &[u8],
    uid: &[u8],
    presence: &mut dyn UserPresence,
) -> Result<(), Sw> {
    prepare(dev, fs, rng)?;
    if uid.is_empty() || uid.len() > 64 || !uid.iter().all(|c| c.is_ascii_graphic() || *c == b' ') {
        return Err(Sw::WRONG_DATA);
    }
    if has(fs, EF_CH_1)? {
        return Err(Sw::CONDITIONS_NOT_SATISFIED);
    }
    let admin = login(dev, fs, rng, PW3_MODE83, admin)?;
    let mut primary = [0; PUBLIC_MAX];
    let mut dec = [0; PUBLIC_MAX];
    let mut aut = [0; PUBLIC_MAX];
    let primary = checked(fs, Role::Sign, &mut primary)?;
    let dec = checked(fs, Role::Decrypt, &mut dec)?;
    let aut = checked(fs, Role::Authenticate, &mut aut)?;
    let (hash, sig_size) = signature_size(primary)?;
    check_capacity([primary, uid, dec, aut], sig_size)?;
    let mut buf = [0; CERT_MAX];
    let mut w = Writer::new(&mut buf);
    w.packet(PacketHeader::PublicKey, primary)?;
    w.packet(PacketHeader::UserId, uid)?;
    let mut signer = Signer {
        card: Local {
            dev,
            fs,
            rng,
            admin,
        },
        pw1: user,
        presence,
        primary,
        hash,
    };
    signer.bind(Role::Sign, uid, &mut w)?;
    w.packet(PacketHeader::PublicSubkey, dec)?;
    signer.bind(Role::Decrypt, dec, &mut w)?;
    w.packet(PacketHeader::PublicSubkey, aut)?;
    signer.bind(Role::Authenticate, aut, &mut w)?;
    fs.put(EF_CH_1, w.bytes()?).map_err(|_| Sw::MEMORY_FAILURE)
}

#[cfg(test)]
#[path = "panel_cert_tests.rs"]
mod tests;
