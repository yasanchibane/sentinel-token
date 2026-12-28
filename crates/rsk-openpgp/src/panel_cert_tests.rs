// SPDX-License-Identifier: AGPL-3.0-only
// Copyright (C) 2026 RS-Key contributors

use super::*;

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
