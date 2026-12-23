use super::*;

const NO_ACKS: Acks = Acks {
    acceptance: false,
    start: false,
    progress: false,
    completion: false,
};

const PING: TelecommandHeader = TelecommandHeader {
    acks: NO_ACKS,
    service: 17,
    subservice: 1,
    source_id: 0x1234,
};
const PING_BYTES: [u8; TELECOMMAND_HEADER_LEN] = [0x20, 0x11, 0x01, 0x12, 0x34];

const PONG: TelemetryHeader = TelemetryHeader {
    service: 17,
    subservice: 2,
    message_count: 0x0102,
    destination_id: 0x1234,
    time: Time {
        seconds: 0x0506_0708,
        fraction: 0x090A,
    },
};
const PONG_BYTES: [u8; TELEMETRY_HEADER_LEN] = [
    0x20, 0x11, 0x02, 0x01, 0x02, 0x12, 0x34, 0x05, 0x06, 0x07, 0x08, 0x09, 0x0A,
];

#[test]
fn telecommand_matches_known_bytes() {
    assert_eq!(PING.encode(), PING_BYTES);
    assert_eq!(TelecommandHeader::decode(&PING_BYTES), Ok(PING));
}

#[test]
fn telemetry_matches_known_bytes() {
    assert_eq!(PONG.encode(), PONG_BYTES);
    assert_eq!(TelemetryHeader::decode(&PONG_BYTES), Ok(PONG));
}

#[test]
fn each_ack_uses_its_own_bit() {
    let acceptance = Acks {
        acceptance: true,
        ..NO_ACKS
    };
    let start = Acks {
        start: true,
        ..NO_ACKS
    };
    let progress = Acks {
        progress: true,
        ..NO_ACKS
    };
    let completion = Acks {
        completion: true,
        ..NO_ACKS
    };
    for (acks, first_byte) in [
        (acceptance, 0x28),
        (start, 0x24),
        (progress, 0x22),
        (completion, 0x21),
    ] {
        let header = TelecommandHeader { acks, ..PING };
        let bytes = header.encode();
        assert_eq!(bytes[0], first_byte);
        assert_eq!(TelecommandHeader::decode(&bytes), Ok(header));
    }
}

#[test]
fn refuses_another_pus_version() {
    let mut telecommand = PING_BYTES;
    telecommand[0] = 0x10;
    let mut telemetry = PONG_BYTES;
    telemetry[0] = 0x10;
    assert_eq!(
        TelecommandHeader::decode(&telecommand),
        Err(DecodeError::UnsupportedVersion)
    );
    assert_eq!(
        TelemetryHeader::decode(&telemetry),
        Err(DecodeError::UnsupportedVersion)
    );
}

#[test]
fn ignores_the_clock_status() {
    let mut bytes = PONG_BYTES;
    bytes[0] |= 0x0F;
    assert_eq!(TelemetryHeader::decode(&bytes), Ok(PONG));
}
