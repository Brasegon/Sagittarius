//! ```
//! use protocol::can::Message;
//!
//! // Avancer en tournant à gauche.
//! let setpoint = Message::SpeedSetpoint {
//!     left_mm_s: 200,
//!     right_mm_s: 300,
//! };
//!
//! let frame = setpoint.encode();
//! assert_eq!(frame.id(), 0x100);
//! assert_eq!(frame.data(), [0x00, 0xC8, 0x01, 0x2C]);
//! assert_eq!(Message::decode(frame.id(), frame.data()), Ok(setpoint));
//! ```

/// Taille maximale des données d'une trame, en octets.
pub const MAX_DATA_LEN: usize = 8;

const EMERGENCY_STOP_ID: u16 = 0x010;
const SPEED_SETPOINT_ID: u16 = 0x100;
const MOTOR_STATUS_ID: u16 = 0x110;
const HEARTBEAT_BASE_ID: u16 = 0x700;
const HEARTBEAT_LAST_ID: u16 = 0x7FF;

/// Message échangé entre deux cartes.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Message {
    /// Arrêt d'urgence, émis par l'ordinateur de bord.
    EmergencyStop,
    /// Consigne de vitesse, émise par l'ordinateur de bord.
    SpeedSetpoint {
        /// Vitesse demandée à gauche, en millimètres par seconde.
        left_mm_s: i16,
        /// Vitesse demandée à droite, en millimètres par seconde.
        right_mm_s: i16,
    },
    /// État des moteurs, émis par la carte moteurs.
    MotorStatus {
        /// Vitesse mesurée à gauche, en millimètres par seconde.
        left_mm_s: i16,
        /// Vitesse mesurée à droite, en millimètres par seconde.
        right_mm_s: i16,
        /// État du moteur gauche.
        left: MotorState,
        /// État du moteur droit.
        right: MotorState,
        /// État de la carte moteurs.
        board: MotorBoardState,
    },
    /// Signal de vie, émis par chaque carte.
    Heartbeat {
        /// Numéro de la carte.
        node: u8,
    },
}

/// État d'un moteur, constaté par la carte moteurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorState {
    /// Fonctionnement normal.
    Normal = 0,
    /// Ne tourne pas malgré la consigne.
    NotTurning = 1,
    /// Défaut signalé par le driver.
    DriverFault = 2,
}

/// État de la carte moteurs.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum MotorBoardState {
    /// Moteurs pilotés.
    Active = 0,
    /// Moteurs coupés, faute de consigne.
    SetpointLost = 1,
    /// Moteurs coupés par un arrêt d'urgence.
    EmergencyStop = 2,
    /// Moteurs coupés à la suite d'une panne.
    Fault = 3,
}

/// Trame prête à être envoyée sur le bus.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Frame {
    id: u16,
    data: [u8; MAX_DATA_LEN],
    len: usize,
}

/// Trame reçue refusée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// L'identifiant ne correspond à aucun message connu.
    UnknownId,
    /// Le nombre d'octets ne correspond pas au message.
    WrongLength,
    /// Un code d'état n'est pas défini.
    UnknownCode,
}

impl Frame {
    fn new(id: u16, content: &[u8]) -> Self {
        let mut data = [0; MAX_DATA_LEN];
        data[..content.len()].copy_from_slice(content);
        Frame {
            id,
            data,
            len: content.len(),
        }
    }

    /// Identifiant de la trame, sur 11 bits.
    pub fn id(&self) -> u16 {
        self.id
    }

    /// Données utiles de la trame.
    pub fn data(&self) -> &[u8] {
        &self.data[..self.len]
    }
}

impl MotorState {
    fn from_code(code: u8) -> Result<Self, DecodeError> {
        match code {
            0 => Ok(MotorState::Normal),
            1 => Ok(MotorState::NotTurning),
            2 => Ok(MotorState::DriverFault),
            _ => Err(DecodeError::UnknownCode),
        }
    }
}

impl MotorBoardState {
    fn from_code(code: u8) -> Result<Self, DecodeError> {
        match code {
            0 => Ok(MotorBoardState::Active),
            1 => Ok(MotorBoardState::SetpointLost),
            2 => Ok(MotorBoardState::EmergencyStop),
            3 => Ok(MotorBoardState::Fault),
            _ => Err(DecodeError::UnknownCode),
        }
    }
}

impl Message {
    /// Convertit le message en trame.
    pub fn encode(&self) -> Frame {
        match *self {
            Message::EmergencyStop => Frame::new(EMERGENCY_STOP_ID, &[]),
            Message::SpeedSetpoint {
                left_mm_s,
                right_mm_s,
            } => {
                let [left_high, left_low] = left_mm_s.to_be_bytes();
                let [right_high, right_low] = right_mm_s.to_be_bytes();
                Frame::new(
                    SPEED_SETPOINT_ID,
                    &[left_high, left_low, right_high, right_low],
                )
            }
            Message::MotorStatus {
                left_mm_s,
                right_mm_s,
                left,
                right,
                board,
            } => {
                let [left_high, left_low] = left_mm_s.to_be_bytes();
                let [right_high, right_low] = right_mm_s.to_be_bytes();
                Frame::new(
                    MOTOR_STATUS_ID,
                    &[
                        left_high,
                        left_low,
                        right_high,
                        right_low,
                        left as u8,
                        right as u8,
                        board as u8,
                    ],
                )
            }
            Message::Heartbeat { node } => Frame::new(HEARTBEAT_BASE_ID + u16::from(node), &[]),
        }
    }

    /// Relit un message à partir de l'identifiant et des données d'une trame.
    pub fn decode(id: u16, data: &[u8]) -> Result<Self, DecodeError> {
        match id {
            EMERGENCY_STOP_ID => match data {
                [] => Ok(Message::EmergencyStop),
                _ => Err(DecodeError::WrongLength),
            },
            SPEED_SETPOINT_ID => match *data {
                [left_high, left_low, right_high, right_low] => Ok(Message::SpeedSetpoint {
                    left_mm_s: i16::from_be_bytes([left_high, left_low]),
                    right_mm_s: i16::from_be_bytes([right_high, right_low]),
                }),
                _ => Err(DecodeError::WrongLength),
            },
            MOTOR_STATUS_ID => match *data {
                [
                    left_high,
                    left_low,
                    right_high,
                    right_low,
                    left,
                    right,
                    board,
                ] => Ok(Message::MotorStatus {
                    left_mm_s: i16::from_be_bytes([left_high, left_low]),
                    right_mm_s: i16::from_be_bytes([right_high, right_low]),
                    left: MotorState::from_code(left)?,
                    right: MotorState::from_code(right)?,
                    board: MotorBoardState::from_code(board)?,
                }),
                _ => Err(DecodeError::WrongLength),
            },
            HEARTBEAT_BASE_ID..=HEARTBEAT_LAST_ID => match data {
                [] => Ok(Message::Heartbeat {
                    node: (id - HEARTBEAT_BASE_ID) as u8,
                }),
                _ => Err(DecodeError::WrongLength),
            },
            _ => Err(DecodeError::UnknownId),
        }
    }
}

#[cfg(test)]
mod tests;
