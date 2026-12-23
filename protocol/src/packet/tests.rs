use super::*;
use crate::pus::Acks;
use crate::time::Time;

const PING: Telecommand = Telecommand {
    apid: 0x042,
    sequence_count: 1,
    header: TelecommandHeader {
        acks: Acks {
            acceptance: true,
            start: true,
            progress: true,
            completion: true,
        },
        service: 17,
        subservice: 1,
        source_id: 0,
    },
    data: &[],
};
const PING_BYTES: [u8; 13] = [
    0x18, 0x42, 0xC0, 0x01, 0x00, 0x06, 0x2F, 0x11, 0x01, 0x00, 0x00, 0x92, 0x1B,
];

const PONG: Telemetry = Telemetry {
    apid: 0x042,
    sequence_count: 0,
    header: TelemetryHeader {
        service: 17,
        subservice: 2,
        message_count: 0,
        destination_id: 0,
        time: Time {
            seconds: 10,
            fraction: 0x8000,
        },
    },
    data: &[],
};
const PONG_BYTES: [u8; 21] = [
    0x08, 0x42, 0xC0, 0x00, 0x00, 0x0E, 0x20, 0x11, 0x02, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00, 0x00,
    0x0A, 0x80, 0x00, 0x25, 0x24,
];

/// Recalcule le CRC, pour tester les contrôles qui viennent après lui.
fn fix_crc(packet: &mut [u8]) {
    let crc_start = packet.len() - CRC_LEN;
    let crc = crc16(&packet[..crc_start]);
    packet[crc_start..].copy_from_slice(&crc.to_be_bytes());
}

#[test]
fn telecommand_matches_known_bytes() {
    let mut buffer = [0; 64];
    assert_eq!(PING.encode(&mut buffer), Ok(PING_BYTES.len()));
    assert_eq!(buffer[..PING_BYTES.len()], PING_BYTES);
    assert_eq!(Telecommand::decode(&PING_BYTES), Ok(PING));
}

#[test]
fn telemetry_matches_known_bytes() {
    let mut buffer = [0; 64];
    assert_eq!(PONG.encode(&mut buffer), Ok(PONG_BYTES.len()));
    assert_eq!(buffer[..PONG_BYTES.len()], PONG_BYTES);
    assert_eq!(Telemetry::decode(&PONG_BYTES), Ok(PONG));
}

#[test]
fn data_survives_the_trip() {
    let mut buffer = [0; 64];
    let telecommand = Telecommand {
        data: &[1, 2, 3],
        ..PING
    };
    let len = telecommand.encode(&mut buffer).unwrap();
    assert_eq!(Telecommand::decode(&buffer[..len]), Ok(telecommand));

    let telemetry = Telemetry {
        data: &[4, 5, 6, 7],
        ..PONG
    };
    let len = telemetry.encode(&mut buffer).unwrap();
    assert_eq!(Telemetry::decode(&buffer[..len]), Ok(telemetry));
}

#[test]
fn needs_a_large_enough_buffer() {
    let mut exact = [0; PING_BYTES.len()];
    let mut too_small = [0; PING_BYTES.len() - 1];
    assert!(PING.encode(&mut exact).is_ok());
    assert_eq!(
        PING.encode(&mut too_small),
        Err(EncodeError::BufferTooSmall)
    );
}

#[test]
fn refuses_unusable_apids() {
    let mut buffer = [0; 64];
    for (apid, error) in [
        (0, EncodeError::ReservedApid),
        (MAX_APID, EncodeError::ReservedApid),
        (
            MAX_APID + 1,
            EncodeError::Header(space_packet::EncodeError::ApidTooLarge),
        ),
    ] {
        assert_eq!(Telecommand { apid, ..PING }.encode(&mut buffer), Err(error));
    }
}

#[test]
fn never_accepts_a_damaged_packet() {
    for index in 0..PING_BYTES.len() {
        for bit in 0..8 {
            let mut damaged = PING_BYTES;
            damaged[index] ^= 1 << bit;
            assert!(Telecommand::decode(&damaged).is_err());
        }
    }
    let mut damaged = PING_BYTES;
    damaged[8] = 3;
    assert_eq!(Telecommand::decode(&damaged), Err(DecodeError::WrongCrc));
}

#[test]
fn refuses_a_wrong_length() {
    for len in 0..PING_BYTES.len() {
        assert_eq!(
            Telecommand::decode(&PING_BYTES[..len]),
            Err(DecodeError::WrongLength)
        );
    }
    let mut too_long = [0; PING_BYTES.len() + 1];
    too_long[..PING_BYTES.len()].copy_from_slice(&PING_BYTES);
    assert_eq!(
        Telecommand::decode(&too_long),
        Err(DecodeError::WrongLength)
    );
}

#[test]
fn refuses_a_packet_too_short_for_its_headers() {
    // Un seul octet de données : même pas la place du CRC.
    let without_crc = [0x18, 0x42, 0xC0, 0x01, 0x00, 0x00, 0x2F];
    assert_eq!(
        Telecommand::decode(&without_crc),
        Err(DecodeError::WrongLength)
    );
    // CRC valide, mais en-tête PUS coupé.
    let mut cut = [0x18, 0x42, 0xC0, 0x01, 0x00, 0x03, 0x2F, 0x11, 0, 0];
    fix_crc(&mut cut);
    assert_eq!(Telecommand::decode(&cut), Err(DecodeError::WrongLength));
}

#[test]
fn refuses_the_wrong_kind_of_packet() {
    assert_eq!(
        Telecommand::decode(&PONG_BYTES),
        Err(DecodeError::WrongType)
    );
    assert_eq!(Telemetry::decode(&PING_BYTES), Err(DecodeError::WrongType));

    let mut without_secondary_header = PING_BYTES;
    without_secondary_header[0] = 0x10;
    fix_crc(&mut without_secondary_header);
    assert_eq!(
        Telecommand::decode(&without_secondary_header),
        Err(DecodeError::NoSecondaryHeader)
    );

    let mut other_pus_version = PING_BYTES;
    other_pus_version[6] = 0x1F;
    fix_crc(&mut other_pus_version);
    assert_eq!(
        Telecommand::decode(&other_pus_version),
        Err(DecodeError::Pus(pus::DecodeError::UnsupportedVersion))
    );
}
