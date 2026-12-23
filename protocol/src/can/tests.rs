use super::*;

const SETPOINT: Message = Message::SpeedSetpoint {
    left_mm_s: 0x0102,
    right_mm_s: -2,
};
const STATUS: Message = Message::MotorStatus {
    left_mm_s: 0,
    right_mm_s: -300,
    left: MotorState::NotTurning,
    right: MotorState::Normal,
    board: MotorBoardState::Fault,
};
const STATUS_BYTES: [u8; 7] = [0x00, 0x00, 0xFE, 0xD4, 1, 0, 3];

fn assert_matches(message: Message, id: u16, data: &[u8]) {
    let frame = message.encode();
    assert_eq!(frame.id(), id);
    assert_eq!(frame.data(), data);
    assert_eq!(Message::decode(id, data), Ok(message));
}

#[test]
fn messages_match_known_frames() {
    assert_matches(Message::EmergencyStop, 0x010, &[]);
    assert_matches(SETPOINT, 0x100, &[0x01, 0x02, 0xFF, 0xFE]);
    assert_matches(STATUS, 0x110, &STATUS_BYTES);
    assert_matches(Message::Heartbeat { node: 0 }, 0x700, &[]);
    assert_matches(Message::Heartbeat { node: 2 }, 0x702, &[]);
    assert_matches(Message::Heartbeat { node: 255 }, 0x7FF, &[]);
}

#[test]
fn every_state_survives_the_trip() {
    for motor in [
        MotorState::Normal,
        MotorState::NotTurning,
        MotorState::DriverFault,
    ] {
        for board in [
            MotorBoardState::Active,
            MotorBoardState::SetpointLost,
            MotorBoardState::EmergencyStop,
            MotorBoardState::Fault,
        ] {
            let message = Message::MotorStatus {
                left_mm_s: i16::MIN,
                right_mm_s: i16::MAX,
                left: MotorState::Normal,
                right: motor,
                board,
            };
            let frame = message.encode();
            assert_eq!(Message::decode(frame.id(), frame.data()), Ok(message));
        }
    }
}

#[test]
fn refuses_unknown_ids() {
    for id in [0x000, 0x011, 0x101, 0x6FF, 0x800, u16::MAX] {
        assert_eq!(Message::decode(id, &[]), Err(DecodeError::UnknownId));
    }
}

#[test]
fn refuses_a_wrong_length() {
    for (message, extra) in [
        (Message::EmergencyStop, 1),
        (SETPOINT, 5),
        (STATUS, 8),
        (Message::Heartbeat { node: 1 }, 1),
    ] {
        let frame = message.encode();
        assert_eq!(
            Message::decode(frame.id(), &[0; MAX_DATA_LEN][..extra]),
            Err(DecodeError::WrongLength)
        );
    }
    assert_eq!(
        Message::decode(0x110, &STATUS_BYTES[..6]),
        Err(DecodeError::WrongLength)
    );
}

#[test]
fn refuses_unknown_codes() {
    // Octets 4 et 5 : moteurs, dernier code défini 2. Octet 6 : carte, dernier code 3.
    for (index, first_unknown) in [(4, 3), (5, 3), (6, 4)] {
        for code in [first_unknown, u8::MAX] {
            let mut bytes = STATUS_BYTES;
            bytes[index] = code;
            assert_eq!(
                Message::decode(0x110, &bytes),
                Err(DecodeError::UnknownCode)
            );
        }
    }
}
