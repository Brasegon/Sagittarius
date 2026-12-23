use super::*;

const TELECOMMAND: Header = Header {
    packet_type: PacketType::Telecommand,
    has_secondary_header: true,
    apid: 0x042,
    sequence_count: 1,
    data_len: 5,
};
const TELECOMMAND_BYTES: [u8; HEADER_LEN] = [0x18, 0x42, 0xC0, 0x01, 0x00, 0x04];

const SMALLEST: Header = Header {
    packet_type: PacketType::Telemetry,
    has_secondary_header: false,
    apid: 0,
    sequence_count: 0,
    data_len: 1,
};

const LARGEST: Header = Header {
    packet_type: PacketType::Telecommand,
    has_secondary_header: true,
    apid: MAX_APID,
    sequence_count: MAX_SEQUENCE_COUNT,
    data_len: MAX_DATA_LEN,
};

#[test]
fn encodes_known_bytes() {
    assert_eq!(TELECOMMAND.encode(), Ok(TELECOMMAND_BYTES));
    assert_eq!(SMALLEST.encode(), Ok([0x00, 0x00, 0xC0, 0x00, 0x00, 0x00]));
    assert_eq!(LARGEST.encode(), Ok([0x1F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]));
}

#[test]
fn decodes_what_it_encodes() {
    for header in [TELECOMMAND, SMALLEST, LARGEST] {
        let bytes = header.encode().unwrap();
        assert_eq!(Header::decode(&bytes), Ok(header));
    }
}

#[test]
fn each_flag_changes_only_its_own_bit() {
    let telecommand = Header {
        packet_type: PacketType::Telecommand,
        ..SMALLEST
    };
    let with_secondary_header = Header {
        has_secondary_header: true,
        ..SMALLEST
    };
    assert_eq!(telecommand.encode().unwrap()[0], 0b0001_0000);
    assert_eq!(with_secondary_header.encode().unwrap()[0], 0b0000_1000);
}

#[test]
fn refuses_values_that_do_not_fit() {
    let apid = Header {
        apid: MAX_APID + 1,
        ..SMALLEST
    };
    let sequence_count = Header {
        sequence_count: MAX_SEQUENCE_COUNT + 1,
        ..SMALLEST
    };
    let no_data = Header {
        data_len: 0,
        ..SMALLEST
    };
    let too_much_data = Header {
        data_len: MAX_DATA_LEN + 1,
        ..SMALLEST
    };
    assert_eq!(apid.encode(), Err(EncodeError::ApidTooLarge));
    assert_eq!(
        sequence_count.encode(),
        Err(EncodeError::SequenceCountTooLarge)
    );
    assert_eq!(no_data.encode(), Err(EncodeError::InvalidDataLen));
    assert_eq!(too_much_data.encode(), Err(EncodeError::InvalidDataLen));
}

#[test]
fn refuses_an_unknown_version() {
    let mut bytes = TELECOMMAND_BYTES;
    bytes[0] |= 0b0010_0000;
    assert_eq!(Header::decode(&bytes), Err(DecodeError::UnsupportedVersion));
}

#[test]
fn refuses_a_segmented_packet() {
    // 00 : milieu, 01 : début, 10 : fin.
    for flags in [0b00, 0b01, 0b10] {
        let mut bytes = TELECOMMAND_BYTES;
        bytes[2] = flags << 6;
        assert_eq!(Header::decode(&bytes), Err(DecodeError::Segmented));
    }
}
