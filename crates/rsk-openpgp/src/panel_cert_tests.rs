// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;
use rsk_fs::storage::ram::RamStorage;

fn public_slot(role: Role, attr: &[u8]) -> Result<Fs<RamStorage>, Sw> {
    let mut fs = Fs::new(RamStorage::new());
    fs.put(role.timestamp(), &[0, 0, 0, 1])
        .map_err(|_| Sw::MEMORY_FAILURE)?;
    let (_, value) = attr.split_first().ok_or(Sw::WRONG_DATA)?;
    fs.put(slot_algo_fid(role.key()), value)
        .map_err(|_| Sw::MEMORY_FAILURE)?;
    Ok(fs)
}

#[test]
fn fingerprint_covers_the_key_header_and_every_byte_of_a_full_packet() -> Result<(), Sw> {
    let body = [0x55; PUBLIC_MAX];
    let len = u16::try_from(body.len()).map_err(|_| Sw::WRONG_LENGTH)?;
    let mut framed = vec![0x99];
    framed.extend(len.to_be_bytes());
    framed.extend(body);
    assert_eq!(framed.len(), FINGERPRINT_CAPACITY);
    assert_eq!(digest(&body)?, rsk_crypto::sha1(&framed));
    Ok(())
}

#[test]
fn largest_public_keys_fit_both_sides_of_a_subkey_binding() -> Result<(), Sw> {
    let role = Role::Sign;
    let mut fs = public_slot(role, dobj::ATTR_RSA4K)?;
    let mut data = [0; rsk_rsa::MAX_RSA_PUBDO];
    let (header, body) = data.split_at_mut_checked(5).ok_or(Sw::WRONG_LENGTH)?;
    let n = rsk_rsa::make_rsa_pub_body(&[0xa5; 512], &[1, 0, 1], body);
    let [hi, lo] = u16::try_from(n)
        .map_err(|_| Sw::WRONG_LENGTH)?
        .to_be_bytes();
    header.copy_from_slice(&[0x7f, 0x49, 0x82, hi, lo]);
    fs.put(
        slot_pub_fid(role.key()),
        data.get(..n + 5).ok_or(Sw::WRONG_LENGTH)?,
    )
    .map_err(|_| Sw::MEMORY_FAILURE)?;
    let mut key = [0; PUBLIC_MAX];
    let len = public_key(&mut fs, role, &mut key)?;
    let packet = key.get(..len).ok_or(Sw::WRONG_LENGTH)?;
    assert_eq!(len, 6 + 2 + 512 + 2 + 3);
    assert!(packet.starts_with(&[4, 0, 0, 0, 1, ALGO_RSA, 0x10, 0]));
    assert!(packet.ends_with(&[0, 17, 1, 0, 1]));
    let mut buf = [0; BINDING_CAPACITY];
    assert!(buf.len() <= CERT_MAX);
    let mut w = Writer::new(&mut buf);
    w.prefix(packet)?;
    w.prefix(packet)?;
    w.put(&[0; 15])?;
    w.put(&[4, 0xff, 0, 0, 0, 15])?;
    assert_eq!(w.bytes()?.len(), 2 * (len + 3) + 21);
    Ok(())
}

#[test]
fn uncompressed_points_require_both_a_valid_size_and_prefix() -> Result<(), Sw> {
    let role = Role::Sign;
    let mut fs = public_slot(role, dobj::ATTR_P256R1)?;
    for (size, prefix) in [(65u8, 4), (65, 3), (64, 4)] {
        let mut data = [1; 70];
        data.get_mut(..6)
            .ok_or(Sw::WRONG_LENGTH)?
            .copy_from_slice(&[0x7f, 0x49, 2 + size, 0x86, size, prefix]);
        fs.put(
            slot_pub_fid(role.key()),
            data.get(..5 + usize::from(size)).ok_or(Sw::WRONG_LENGTH)?,
        )
        .map_err(|_| Sw::MEMORY_FAILURE)?;
        let result = public_key(&mut fs, role, &mut [0; PUBLIC_MAX]);
        if (size, prefix) == (65, 4) {
            assert!(result.is_ok());
        } else {
            assert_eq!(result, Err(Sw::WRONG_DATA));
        }
    }
    Ok(())
}

#[test]
fn public_packets_keep_their_tags_and_the_one_to_two_octet_length_boundary() -> Result<(), Sw> {
    for (tag, header) in [
        (PacketHeader::Signature, 0xc2),
        (PacketHeader::PublicKey, 0xc6),
        (PacketHeader::UserId, 0xcd),
        (PacketHeader::PublicSubkey, 0xce),
    ] {
        for (size, length) in [
            (0, &[0][..]),
            (191, &[191]),
            (192, &[0xc0, 0]),
            (449, &[0xc1, 1]),
        ] {
            let body = [0x5a; 449].get(..size).ok_or(Sw::WRONG_LENGTH)?;
            let mut out = [0; 452];
            let mut writer = Writer::new(&mut out);
            writer.packet(tag, body)?;
            let payload = writer
                .bytes()?
                .strip_prefix(&[header])
                .and_then(|b| b.strip_prefix(length));
            assert_eq!(payload, Some(body));
            let short = out.get_mut(..size + length.len()).ok_or(Sw::WRONG_LENGTH)?;
            assert_eq!(Writer::new(short).packet(tag, body), Err(Sw::WRONG_LENGTH));
        }
    }
    Ok(())
}

#[test]
fn certificate_capacity_counts_every_packet_header_and_all_three_bindings() {
    // Three 3-byte key headers, a 2-byte ID header and three 147-byte signatures.
    let parts: [&[u8]; 4] = [&[0; 511], &[0; 64], &[0; 511], &[0; 510]];
    assert_eq!(check_capacity(parts, 145), Ok(()));
    assert_eq!(check_capacity(parts, 146), Err(Sw::WRONG_LENGTH));
    let mut longer = parts;
    longer[3] = &[0; 511];
    assert_eq!(check_capacity(longer, 145), Err(Sw::WRONG_LENGTH));
    // A 192-byte key body is the first with a two-octet length.
    assert_eq!(
        check_capacity([&[0; 192], &[0; 64], &[0; 500], &[0; 505]], 256),
        Err(Sw::WRONG_LENGTH)
    );
}

#[test]
fn mpi_and_key_prefixes_use_big_endian_bit_and_byte_lengths() -> Result<(), Sw> {
    let mut out = [0; 12];
    let mut writer = Writer::new(&mut out);
    writer.mpi(&[0, 0x02, 0x80])?;
    writer.prefix(&[4, 5, 6])?;
    assert_eq!(writer.bytes()?, &[0, 10, 2, 0x80, 0x99, 0, 3, 4, 5, 6]);
    assert_eq!(writer.mpi(&[0; 2]), Err(Sw::WRONG_DATA));
    assert_eq!(writer.short(65_536), Err(Sw::WRONG_LENGTH));
    Ok(())
}

#[test]
fn reserved_signature_sizes_include_mpi_headers_and_partial_octets() {
    let mut primary = [4, 0, 0, 0, 1, ALGO_RSA, 8, 0];
    assert_eq!(signature_size(&primary), Ok((8, 287)));
    primary[7] = 1;
    assert_eq!(signature_size(&primary), Ok((8, 288)));
    assert_eq!(signature_size(&primary[..7]), Err(Sw::WRONG_DATA));
    primary[5] = ALGO_EDDSA;
    assert_eq!(signature_size(&primary), Ok((8, 97)));
    primary[5] = ALGO_ECDSA;
    let mut p384 = primary[..7].to_vec();
    p384.extend(dobj::ATTR_P384R1.iter().skip(2));
    assert_eq!(signature_size(&p384), Ok((9, 129)));
    assert_eq!(signature_size(&primary), Ok((8, 97)));
}
