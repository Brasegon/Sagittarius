use super::*;
use crate::packet::Packet;
use crate::space_packet::PacketType;

#[test]
fn encodes_a_ping() {
    let mut buffer = [0xAA; 4];
    assert_eq!(Command::Ping.encode(&mut buffer), Ok(1));
    // Seule la première case est écrite.
    assert_eq!(buffer, [0x01, 0xAA, 0xAA, 0xAA]);
}

#[test]
fn needs_a_large_enough_buffer() {
    assert_eq!(
        Command::Ping.encode(&mut []),
        Err(EncodeError::BufferTooSmall)
    );
}

#[test]
fn decodes_a_ping() {
    assert_eq!(Command::decode(&[0x01]), Ok(Command::Ping));
}

#[test]
fn refuses_a_wrong_length() {
    assert_eq!(Command::decode(&[]), Err(DecodeError::WrongLength));
    assert_eq!(
        Command::decode(&[0x01, 0x00]),
        Err(DecodeError::WrongLength)
    );
}

#[test]
fn refuses_an_unknown_command() {
    for code in [0x00, 0x02, 0xFF] {
        assert_eq!(Command::decode(&[code]), Err(DecodeError::UnknownCommand));
    }
}

#[test]
fn ping_survives_the_trip_in_a_packet() {
    let mut data = [0; 16];
    let data_len = Command::Ping.encode(&mut data).unwrap();
    let packet = Packet::new(PacketType::Telecommand, 0x001, 1, &data[..data_len]);

    let mut buffer = [0; 64];
    let len = packet.encode(&mut buffer).unwrap();
    assert_eq!(buffer[..len], [0x10, 0x01, 0xC0, 0x01, 0x00, 0x00, 0x01]);

    let received = Packet::decode(&buffer[..len]).unwrap();
    assert_eq!(Command::decode(received.data), Ok(Command::Ping));
}
