// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

//! Trusted-display administration. Never borrow the USB client's login or MSE.
use crate::{
    Session, consts::*, dobj, init, keypairgen, keys::RsaKey, origin, pin, putdata, terminate,
};
use rsk_crypto::Device;
use rsk_fs::{Fs, KeyFid, Storage};
use rsk_sdk::{Rng, Sw};
use rsk_secret::Secret;

#[path = "panel_cert.rs"]
mod cert;
pub use cert::{CERT_MAX, PUBLIC_MAX, certificate, public_key};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Role {
    Sign,
    Decrypt,
    Authenticate,
}

pub const ROLES: [Role; 3] = [Role::Sign, Role::Decrypt, Role::Authenticate];

impl Role {
    fn key(self) -> KeyFid {
        match self {
            Self::Sign => EF_PK_SIG,
            Self::Decrypt => EF_PK_DEC,
            Self::Authenticate => EF_PK_AUT,
        }
    }
    fn crt(self) -> u8 {
        match self {
            Self::Sign => CRT_SIG,
            Self::Decrypt => CRT_DEC,
            Self::Authenticate => CRT_AUT,
        }
    }
    fn fingerprint(self) -> u16 {
        match self {
            Self::Sign => EF_FP_SIG,
            Self::Decrypt => EF_FP_DEC,
            Self::Authenticate => EF_FP_AUT,
        }
    }
    fn timestamp(self) -> u16 {
        match self {
            Self::Sign => EF_TS_SIG,
            Self::Decrypt => EF_TS_DEC,
            Self::Authenticate => EF_TS_AUT,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Algorithm {
    Curve25519,
    P256,
    P384,
    Rsa2048,
    Rsa3072,
    Rsa4096,
}

impl Algorithm {
    pub fn rsa_bits(self) -> Option<usize> {
        match self {
            Self::Rsa2048 => Some(2048),
            Self::Rsa3072 => Some(3072),
            Self::Rsa4096 => Some(4096),
            _ => None,
        }
    }
    fn attributes(self, role: Role) -> &'static [u8] {
        match self {
            Self::Curve25519 if role == Role::Decrypt => dobj::ATTR_CV25519,
            Self::Curve25519 => dobj::ATTR_ED25519,
            Self::P256 => dobj::ATTR_P256R1,
            Self::P384 => dobj::ATTR_P384R1,
            Self::Rsa2048 => dobj::ATTR_RSA2K,
            Self::Rsa3072 => dobj::ATTR_RSA3K,
            Self::Rsa4096 => dobj::ATTR_RSA4K,
        }
    }
}

#[derive(Clone, Copy)]
pub enum Touch {
    Off,
    On,
    Permanent,
}

pub enum Action<'a> {
    Generate {
        role: Role,
        algo: Algorithm,
        time: u32,
        touch: Touch,
        rsa: Option<&'a RsaKey>,
    },
    Set {
        algo: Algorithm,
        time: u32,
        touch: Touch,
    },
    Delete(Role),
    Touch(Role, Touch),
    ChangeUser(&'a [u8]),
    ChangeAdmin(&'a [u8]),
    ResetCode(&'a [u8]),
    Unblock(&'a [u8]),
    Recover(&'a [u8]),
    Name(&'a [u8]),
    Login(&'a [u8]),
    Language(&'a [u8]),
    DeleteCertificate,
}

fn check(sw: Sw) -> Result<(), Sw> {
    if sw.is_ok() { Ok(()) } else { Err(sw) }
}

pub fn prepare<S: Storage>(dev: &Device, fs: &mut Fs<S>, rng: &mut dyn Rng) -> Result<(), Sw> {
    if fs.storage_state() != rsk_fs::storage::StorageState::Ready {
        return Err(Sw::MEMORY_FAILURE);
    }
    if let Some(sw) = terminate::lifecycle(fs).refusal() {
        return Err(sw);
    }
    init::scan_files(dev, fs, rng).map_err(|_| Sw::MEMORY_FAILURE)?;
    let mut kdf = [0; 3];
    if fs
        .try_read(EF_KDF, &mut kdf)
        .map_err(|_| Sw::MEMORY_FAILURE)?
        != Some(kdf.len())
        || kdf != init::KDF_DEFAULT
    {
        return Err(Sw::CONDITIONS_NOT_SATISFIED);
    }
    Ok(())
}

fn login<S: Storage>(
    dev: &Device,
    fs: &mut Fs<S>,
    rng: &mut dyn Rng,
    mode: u8,
    code: &[u8],
) -> Result<Session, Sw> {
    if code.is_empty() {
        return Err(Sw::WRONG_LENGTH);
    }
    let mut session = Session::new();
    check(pin::verify(dev, fs, &mut session, rng, 0, mode, code))?;
    Ok(session)
}

pub fn verify_admin<S: Storage>(
    dev: &Device,
    fs: &mut Fs<S>,
    rng: &mut dyn Rng,
    code: &[u8],
) -> Result<(), Sw> {
    prepare(dev, fs, rng)?;
    login(dev, fs, rng, PW3_MODE83, code).map(|_| ())
}

fn has<S: Storage>(fs: &mut Fs<S>, fid: u16) -> Result<bool, Sw> {
    fs.try_has_data(fid).map_err(|_| Sw::MEMORY_FAILURE)
}

fn vacant<S: Storage>(fs: &mut Fs<S>, role: Role, touch: Touch) -> Result<(), Sw> {
    let mut policy = [0; 2];
    let len = fs
        .try_read(slot_uif(role.key()), &mut policy)
        .map_err(|_| Sw::MEMORY_FAILURE)?;
    if len != Some(2) || (policy[0] == UIF_PERMANENT && !matches!(touch, Touch::Permanent)) {
        return Err(Sw::CONDITIONS_NOT_SATISFIED);
    }
    if fs.try_has_key(role.key()).map_err(|_| Sw::MEMORY_FAILURE)?
        || has(fs, slot_pub_fid(role.key()))?
        || has(fs, role.fingerprint())?
        || has(fs, role.timestamp())?
    {
        return Err(Sw::CONDITIONS_NOT_SATISFIED);
    }
    Ok(())
}

fn remove<S: Storage>(fs: &mut Fs<S>, role: Role) -> Result<(), Sw> {
    for fid in EF_CH_1..=EF_CH_3 {
        if has(fs, fid)? {
            return Err(Sw::CONDITIONS_NOT_SATISFIED);
        }
    }
    fs.delete_key(role.key()).map_err(|_| Sw::MEMORY_FAILURE)?;
    for fid in [
        slot_pub_fid(role.key()),
        role.fingerprint(),
        role.timestamp(),
    ] {
        fs.force_delete(fid).map_err(|_| Sw::MEMORY_FAILURE)?;
    }
    origin::mark(fs, role.key(), origin::ORIGIN_IMPORTED)
}

fn set_touch<S: Storage>(
    fs: &mut Fs<S>,
    session: &Session,
    role: Role,
    touch: Touch,
) -> Result<(), Sw> {
    let mode = match touch {
        Touch::Off => 0,
        Touch::On => 1,
        Touch::Permanent => UIF_PERMANENT,
    };
    check(putdata::put_data(
        fs,
        session,
        slot_uif(role.key()),
        &[mode, 0x20],
    ))
}

struct Local<'a, S: Storage> {
    dev: &'a Device<'a>,
    fs: &'a mut Fs<S>,
    rng: &'a mut dyn Rng,
    admin: Session,
}

impl<S: Storage> Local<'_, S> {
    fn generate(
        &mut self,
        role: Role,
        algo: Algorithm,
        time: u32,
        touch: Touch,
        rsa: Option<&RsaKey>,
    ) -> Result<(), Sw> {
        if time == 0 || algo.rsa_bits() != rsa.map(|key| key.size() * 8) {
            return Err(Sw::WRONG_DATA);
        }
        vacant(self.fs, role, touch)?;
        let attr = algo.attributes(role).get(1..).ok_or(Sw::WRONG_DATA)?;
        let mut buf = [0; 16];
        let value = buf.get_mut(..attr.len()).ok_or(Sw::WRONG_LENGTH)?;
        value.copy_from_slice(attr);
        if role == Role::Decrypt && value.first() == Some(&ALGO_ECDSA) {
            *value.first_mut().ok_or(Sw::WRONG_LENGTH)? = ALGO_ECDH
        }
        set_touch(self.fs, &self.admin, role, touch)?;
        check(putdata::put_data(
            self.fs,
            &self.admin,
            slot_algo_fid(role.key()) & !0x1000,
            value,
        ))?;
        let mut out = [0; rsk_rsa::MAX_RSA_PUBDO];
        let (_, sw) = match rsa {
            Some(key) => keypairgen::rsa_generate_finish(
                self.dev,
                self.fs,
                &self.admin,
                self.rng,
                role.key(),
                key,
                &mut out,
            ),
            None => keypairgen::keypair_gen(
                self.dev,
                self.fs,
                &self.admin,
                self.rng,
                0x80,
                0,
                &[role.crt(), 0],
                &mut out,
            ),
        };
        check(sw)?;
        check(putdata::put_data(
            self.fs,
            &self.admin,
            role.timestamp(),
            &time.to_be_bytes(),
        ))?;
        let fp = cert::fingerprint(self.fs, role)?;
        check(putdata::put_data(
            self.fs,
            &self.admin,
            role.fingerprint(),
            &fp,
        ))
    }
}

pub fn apply<S: Storage>(
    dev: &Device,
    fs: &mut Fs<S>,
    rng: &mut dyn Rng,
    code: &[u8],
    action: Action<'_>,
) -> Result<(), Sw> {
    prepare(dev, fs, rng)?;
    if let Action::ChangeUser(new) | Action::ChangeAdmin(new) | Action::Recover(new) = action {
        let mode = if matches!(action, Action::ChangeAdmin(_)) {
            PW3_MODE83
        } else {
            PW1_MODE81
        };
        let recover = matches!(action, Action::Recover(_));
        let mut session = if recover {
            let mut record = Secret::<[u8; 64]>::zeroed();
            if !matches!(fs.try_read(EF_RC, record.expose_mut()), Ok(Some(1..)))
                || usize::from(record.expose()[0]) != code.len()
                || code.is_empty()
            {
                return Err(Sw::WRONG_LENGTH);
            }
            Session::new()
        } else {
            login(dev, fs, rng, mode, code)?
        };
        let mut data = Secret::<[u8; PIN_MAX_LEN * 2]>::zeroed();
        let buf = data
            .expose_mut()
            .get_mut(..code.len().saturating_add(new.len()))
            .ok_or(Sw::WRONG_LENGTH)?;
        let (old, next) = buf
            .split_at_mut_checked(code.len())
            .ok_or(Sw::WRONG_LENGTH)?;
        old.copy_from_slice(code);
        next.copy_from_slice(new);
        return check(if recover {
            pin::reset_retry(dev, fs, &mut session, rng, 0, mode, buf)
        } else {
            pin::change_pin(dev, fs, &mut session, rng, 0, mode, buf)
        });
    }
    let mut admin = login(dev, fs, rng, PW3_MODE83, code)?;
    match action {
        Action::ResetCode(new) => check(pin::put_reset_code(dev, fs, &mut admin, rng, new)),
        Action::Unblock(new) => check(pin::reset_retry(
            dev, fs, &mut admin, rng, 2, PW1_MODE81, new,
        )),
        Action::Name(value) => check(putdata::put_data(fs, &admin, EF_CH_NAME, value)),
        Action::Login(value) => check(putdata::put_data(fs, &admin, EF_LOGIN_DATA, value)),
        Action::Language(value) if value.len() == 2 && value.iter().all(u8::is_ascii_lowercase) => {
            check(putdata::put_data(fs, &admin, EF_LANG_PREF, value))
        }
        Action::Delete(role) => remove(fs, role),
        Action::DeleteCertificate => fs.force_delete(EF_CH_1).map_err(|_| Sw::MEMORY_FAILURE),
        Action::Touch(role, touch) => set_touch(fs, &admin, role, touch),
        Action::Generate {
            role,
            algo,
            time,
            touch,
            rsa,
        } => Local {
            dev,
            fs,
            rng,
            admin,
        }
        .generate(role, algo, time, touch, rsa),
        Action::Set { algo, time, touch } => {
            if algo.rsa_bits().is_some() || has(fs, EF_CH_1)? {
                return Err(Sw::CONDITIONS_NOT_SATISFIED);
            }
            for role in ROLES {
                vacant(fs, role, touch)?
            }
            let mut local = Local {
                dev,
                fs,
                rng,
                admin,
            };
            for role in ROLES {
                local.generate(role, algo, time, touch, None)?
            }
            Ok(())
        }
        _ => Err(Sw::WRONG_DATA),
    }
}

#[cfg(test)]
#[path = "panel_tests.rs"]
mod tests;
