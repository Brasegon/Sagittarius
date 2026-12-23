use super::*;
use crate::pus::{Acks, TELECOMMAND_HEADER_LEN, TelecommandHeader};
use crate::space_packet::{HEADER_LEN, Header, PacketType};

const PING: [u8; 13] = [
    0x18, 0x42, 0xC0, 0x01, 0x00, 0x06, 0x2F, 0x11, 0x01, 0x00, 0x00, 0x92, 0x1B,
];

/// Séquences de l'ECSS-E-ST-70-41C, tableau B-2.
#[test]
fn matches_the_values_of_the_standard() {
    assert_eq!(crc16(&[0x00, 0x00]), 0x1D0F);
    assert_eq!(crc16(&[0x00, 0x00, 0x00]), 0xCC9C);
    assert_eq!(crc16(&[0xAB, 0xCD, 0xEF, 0x01]), 0x04A2);
    assert_eq!(crc16(&[0x14, 0x56, 0xF8, 0x9A, 0x00, 0x01]), 0x7FD5);
}

#[test]
fn complete_packet_gives_zero() {
    assert_eq!(crc16(&PING), 0);
}

#[test]
fn every_single_bit_error_is_detected() {
    for index in 0..PING.len() {
        for bit in 0..8 {
            let mut damaged = PING;
            damaged[index] ^= 1 << bit;
            assert_ne!(crc16(&damaged), 0, "octet {index}, bit {bit}");
        }
    }
}

#[test]
fn builds_a_complete_ping() {
    let primary = Header {
        packet_type: PacketType::Telecommand,
        has_secondary_header: true,
        apid: 0x042,
        sequence_count: 1,
        data_len: TELECOMMAND_HEADER_LEN + CRC_LEN,
    };
    let secondary = TelecommandHeader {
        acks: Acks {
            acceptance: true,
            start: true,
            progress: true,
            completion: true,
        },
        service: 17,
        subservice: 1,
        source_id: 0,
    };

    let mut packet = [0; PING.len()];
    let crc_start = HEADER_LEN + TELECOMMAND_HEADER_LEN;
    packet[..HEADER_LEN].copy_from_slice(&primary.encode().unwrap());
    packet[HEADER_LEN..crc_start].copy_from_slice(&secondary.encode());
    let crc = crc16(&packet[..crc_start]);
    packet[crc_start..].copy_from_slice(&crc.to_be_bytes());

    assert_eq!(packet, PING);
}
