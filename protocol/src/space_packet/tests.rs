use super::*;

// Les limites et les octets attendus sont écrits en dur, d'après la norme : une
// erreur dans les constantes du module est ainsi détectée.

/// Tous les champs à leur valeur minimale.
const SMALLEST: Header = Header {
    packet_type: PacketType::Telemetry,
    has_secondary_header: false,
    apid: 0,
    sequence_count: 0,
    data_len: 1,
};

/// Tous les champs à leur valeur maximale.
const LARGEST: Header = Header {
    packet_type: PacketType::Telecommand,
    has_secondary_header: true,
    apid: 2_047,
    sequence_count: 16_383,
    data_len: 65_536,
};

#[test]
fn encodes_a_telecommand() {
    let header = Header {
        packet_type: PacketType::Telecommand,
        has_secondary_header: true,
        apid: 0x042,
        sequence_count: 1,
        data_len: 5,
    };
    assert_eq!(header.encode(), Ok([0x18, 0x42, 0xC0, 0x01, 0x00, 0x04]));
}

#[test]
fn encodes_a_telemetry() {
    let header = Header {
        packet_type: PacketType::Telemetry,
        has_secondary_header: false,
        apid: 0x123,
        sequence_count: 0x0ABC,
        data_len: 0x0201,
    };
    assert_eq!(header.encode(), Ok([0x01, 0x23, 0xCA, 0xBC, 0x02, 0x00]));
}

#[test]
fn encodes_the_smallest_values() {
    // Seuls les drapeaux de séquence (0b11, paquet complet) sont à 1.
    assert_eq!(SMALLEST.encode(), Ok([0x00, 0x00, 0xC0, 0x00, 0x00, 0x00]));
}

#[test]
fn encodes_the_largest_values() {
    // Seuls les 3 bits de version sont à 0.
    assert_eq!(LARGEST.encode(), Ok([0x1F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]));
}

#[test]
fn each_field_changes_only_its_own_bits() {
    let packet_type = Header {
        packet_type: PacketType::Telecommand,
        ..SMALLEST
    };
    let secondary_header = Header {
        has_secondary_header: true,
        ..SMALLEST
    };
    let apid = Header {
        apid: 2_047,
        ..SMALLEST
    };
    let sequence_count = Header {
        sequence_count: 16_383,
        ..SMALLEST
    };
    let data_len = Header {
        data_len: 65_536,
        ..SMALLEST
    };

    assert_eq!(
        packet_type.encode(),
        Ok([0x10, 0x00, 0xC0, 0x00, 0x00, 0x00])
    );
    assert_eq!(
        secondary_header.encode(),
        Ok([0x08, 0x00, 0xC0, 0x00, 0x00, 0x00])
    );
    assert_eq!(apid.encode(), Ok([0x07, 0xFF, 0xC0, 0x00, 0x00, 0x00]));
    assert_eq!(
        sequence_count.encode(),
        Ok([0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00])
    );
    assert_eq!(data_len.encode(), Ok([0x00, 0x00, 0xC0, 0x00, 0xFF, 0xFF]));
}

#[test]
fn refuses_an_apid_over_11_bits() {
    for apid in [2_048, u16::MAX] {
        let header = Header { apid, ..SMALLEST };
        assert_eq!(header.encode(), Err(EncodeError::ApidTooLarge));
    }
}

#[test]
fn refuses_a_sequence_count_over_14_bits() {
    for sequence_count in [16_384, u16::MAX] {
        let header = Header {
            sequence_count,
            ..SMALLEST
        };
        assert_eq!(header.encode(), Err(EncodeError::SequenceCountTooLarge));
    }
}

#[test]
fn refuses_an_invalid_data_len() {
    for data_len in [0, 65_537, usize::MAX] {
        let header = Header {
            data_len,
            ..SMALLEST
        };
        assert_eq!(header.encode(), Err(EncodeError::InvalidDataLen));
    }
}

#[test]
fn decodes_a_telecommand() {
    let header = Header {
        packet_type: PacketType::Telecommand,
        has_secondary_header: true,
        apid: 0x042,
        sequence_count: 1,
        data_len: 5,
    };
    assert_eq!(
        Header::decode(&[0x18, 0x42, 0xC0, 0x01, 0x00, 0x04]),
        Ok(header)
    );
}

#[test]
fn decodes_a_telemetry() {
    let header = Header {
        packet_type: PacketType::Telemetry,
        has_secondary_header: false,
        apid: 0x123,
        sequence_count: 0x0ABC,
        data_len: 0x0201,
    };
    assert_eq!(
        Header::decode(&[0x01, 0x23, 0xCA, 0xBC, 0x02, 0x00]),
        Ok(header)
    );
}

#[test]
fn decodes_the_smallest_values() {
    assert_eq!(
        Header::decode(&[0x00, 0x00, 0xC0, 0x00, 0x00, 0x00]),
        Ok(SMALLEST)
    );
}

#[test]
fn decodes_the_largest_values() {
    assert_eq!(
        Header::decode(&[0x1F, 0xFF, 0xFF, 0xFF, 0xFF, 0xFF]),
        Ok(LARGEST)
    );
}

#[test]
fn each_bit_group_changes_only_its_own_field() {
    let packet_type = Header {
        packet_type: PacketType::Telecommand,
        ..SMALLEST
    };
    let secondary_header = Header {
        has_secondary_header: true,
        ..SMALLEST
    };
    let apid = Header {
        apid: 2_047,
        ..SMALLEST
    };
    let sequence_count = Header {
        sequence_count: 16_383,
        ..SMALLEST
    };
    // 65 535 et non 65 536 : la taille maximale est vérifiée à part, dans
    // `decodes_the_largest_values`.
    let data_len = Header {
        data_len: 65_535,
        ..SMALLEST
    };

    assert_eq!(
        Header::decode(&[0x10, 0x00, 0xC0, 0x00, 0x00, 0x00]),
        Ok(packet_type)
    );
    assert_eq!(
        Header::decode(&[0x08, 0x00, 0xC0, 0x00, 0x00, 0x00]),
        Ok(secondary_header)
    );
    assert_eq!(
        Header::decode(&[0x07, 0xFF, 0xC0, 0x00, 0x00, 0x00]),
        Ok(apid)
    );
    assert_eq!(
        Header::decode(&[0x00, 0x00, 0xFF, 0xFF, 0x00, 0x00]),
        Ok(sequence_count)
    );
    assert_eq!(
        Header::decode(&[0x00, 0x00, 0xC0, 0x00, 0xFF, 0xFE]),
        Ok(data_len)
    );
}

#[test]
fn refuses_every_version_other_than_0() {
    for version in 1..=7u8 {
        let bytes = [version << 5, 0x00, 0xC0, 0x00, 0x00, 0x00];
        assert_eq!(
            Header::decode(&bytes),
            Err(DecodeError::UnsupportedVersion),
            "version {version}"
        );
    }
}

#[test]
fn refuses_a_segmented_packet() {
    // 0b00 : morceau intermédiaire, 0b01 : premier morceau, 0b10 : dernier morceau.
    for flags in [0b00, 0b01, 0b10u8] {
        let bytes = [0x00, 0x00, flags << 6, 0x00, 0x00, 0x00];
        assert_eq!(
            Header::decode(&bytes),
            Err(DecodeError::Segmented),
            "drapeaux {flags:#04b}"
        );
    }
}

#[test]
fn decode_reverses_encode() {
    for packet_type in [PacketType::Telemetry, PacketType::Telecommand] {
        for has_secondary_header in [false, true] {
            let header = Header {
                packet_type,
                has_secondary_header,
                apid: 0x2A5,
                sequence_count: 0x1C3A,
                data_len: 0x1234,
            };
            let bytes = header.encode().unwrap();
            assert_eq!(Header::decode(&bytes), Ok(header));
        }
    }
}
