use super::*;

const DATA: [u8; 5] = [0x02, 0x00, 0xC8, 0x01, 0x2C];
const BYTES: [u8; 11] = [
    0x10, 0x42, 0xC0, 0x01, 0x00, 0x04, 0x02, 0x00, 0xC8, 0x01, 0x2C,
];

fn packet() -> Packet<'static> {
    Packet::new(PacketType::Telecommand, 0x042, 1, &DATA)
}

#[test]
fn encodes_the_header_then_the_data() {
    let mut buffer = [0xAA; 16];
    assert_eq!(packet().encode(&mut buffer), Ok(BYTES.len()));
    assert_eq!(buffer[..BYTES.len()], BYTES);
    // Le reste du tampon n'est pas touché.
    assert_eq!(buffer[BYTES.len()..], [0xAA; 5]);
}

#[test]
fn encodes_the_smallest_packet() {
    let mut buffer = [0; 7];
    let packet = Packet::new(PacketType::Telemetry, 0x042, 0, &[0x01]);
    assert_eq!(packet.encode(&mut buffer), Ok(7));
    assert_eq!(buffer, [0x00, 0x42, 0xC0, 0x00, 0x00, 0x00, 0x01]);
}

#[test]
fn decodes_the_header_and_the_data() {
    assert_eq!(Packet::decode(&BYTES), Ok(packet()));
}

#[test]
fn announces_the_real_data_len() {
    let mut packet = packet();
    packet.header.data_len = 200;
    let mut buffer = [0; 16];
    assert_eq!(packet.encode(&mut buffer), Ok(BYTES.len()));
    assert_eq!(buffer[..BYTES.len()], BYTES);
}

#[test]
fn needs_a_large_enough_buffer() {
    let mut exact = [0; BYTES.len()];
    let mut too_small = [0; BYTES.len() - 1];
    assert_eq!(packet().encode(&mut exact), Ok(BYTES.len()));
    assert_eq!(
        packet().encode(&mut too_small),
        Err(EncodeError::BufferTooSmall)
    );
}

#[test]
fn refuses_to_encode_an_invalid_header() {
    let mut buffer = [0; 16];
    let without_data = Packet::new(PacketType::Telecommand, 0x042, 1, &[]);
    let apid_too_large = Packet::new(PacketType::Telecommand, 0x800, 1, &DATA);
    assert_eq!(
        without_data.encode(&mut buffer),
        Err(EncodeError::Header(
            space_packet::EncodeError::InvalidDataLen
        ))
    );
    assert_eq!(
        apid_too_large.encode(&mut buffer),
        Err(EncodeError::Header(space_packet::EncodeError::ApidTooLarge))
    );
}

#[test]
fn refuses_a_truncated_packet() {
    for len in 0..BYTES.len() {
        assert_eq!(
            Packet::decode(&BYTES[..len]),
            Err(DecodeError::WrongLength),
            "{len} octets"
        );
    }
}

#[test]
fn refuses_extra_bytes() {
    let mut bytes = [0; BYTES.len() + 1];
    bytes[..BYTES.len()].copy_from_slice(&BYTES);
    assert_eq!(Packet::decode(&bytes), Err(DecodeError::WrongLength));
}

#[test]
fn refuses_an_unsupported_header() {
    let mut bytes = BYTES;
    bytes[0] |= 0b0010_0000;
    assert_eq!(
        Packet::decode(&bytes),
        Err(DecodeError::Header(
            space_packet::DecodeError::UnsupportedVersion
        ))
    );
}
