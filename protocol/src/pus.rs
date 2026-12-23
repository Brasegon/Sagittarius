//! ```
//! use protocol::pus::{Acks, TelecommandHeader};
//!
//! // Ping : service 17, sous-service 1.
//! let header = TelecommandHeader {
//!     acks: Acks {
//!         acceptance: true,
//!         start: false,
//!         progress: false,
//!         completion: true,
//!     },
//!     service: 17,
//!     subservice: 1,
//!     source_id: 0,
//! };
//!
//! let bytes = header.encode();
//! assert_eq!(bytes, [0x29, 0x11, 0x01, 0x00, 0x00]);
//! assert_eq!(TelecommandHeader::decode(&bytes), Ok(header));
//! ```

use crate::time::{TIME_LEN, Time};

/// Taille de l'en-tête d'une télécommande, en octets.
pub const TELECOMMAND_HEADER_LEN: usize = 5;
/// Taille de l'en-tête d'une télémétrie, en octets, heure comprise.
pub const TELEMETRY_HEADER_LEN: usize = 7 + TIME_LEN;

/// Version de PUS décrite par l'ECSS-E-ST-70-41C.
const PUS_VERSION: u8 = 2;

const ACK_ACCEPTANCE: u8 = 1 << 3;
const ACK_START: u8 = 1 << 2;
const ACK_PROGRESS: u8 = 1 << 1;
const ACK_COMPLETION: u8 = 1 << 0;

/// Comptes rendus de réussite demandés par le sol pour une télécommande.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Acks {
    /// La commande a été acceptée.
    pub acceptance: bool,
    /// L'exécution a commencé.
    pub start: bool,
    /// L'exécution avance.
    pub progress: bool,
    /// L'exécution est terminée.
    pub completion: bool,
}

/// En-tête secondaire d'une télécommande.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TelecommandHeader {
    /// Comptes rendus demandés.
    pub acks: Acks,
    /// Service concerné, par exemple 17 pour le test de liaison.
    pub service: u8,
    /// Action demandée dans ce service.
    pub subservice: u8,
    /// Identifiant de l'émetteur de la commande.
    pub source_id: u16,
}

/// En-tête secondaire d'une télémétrie.
///
/// L'état de l'horloge n'est pas géré : il est écrit à 0 et ignoré à la lecture.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct TelemetryHeader {
    /// Service concerné.
    pub service: u8,
    /// Type de compte rendu dans ce service.
    pub subservice: u8,
    /// Compteur de messages de ce type pour ce destinataire, ou 0 s'il n'est pas tenu.
    pub message_count: u16,
    /// Identifiant du destinataire.
    pub destination_id: u16,
    /// Heure du compte rendu.
    pub time: Time,
}

/// En-tête reçu non pris en charge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// La version de PUS n'est pas la 2.
    UnsupportedVersion,
}

impl TelecommandHeader {
    /// Convertit l'en-tête en octets.
    pub fn encode(&self) -> [u8; TELECOMMAND_HEADER_LEN] {
        // Version (4 bits), comptes rendus demandés (4).
        let mut version_and_acks = PUS_VERSION << 4;
        if self.acks.acceptance {
            version_and_acks |= ACK_ACCEPTANCE;
        }
        if self.acks.start {
            version_and_acks |= ACK_START;
        }
        if self.acks.progress {
            version_and_acks |= ACK_PROGRESS;
        }
        if self.acks.completion {
            version_and_acks |= ACK_COMPLETION;
        }

        let [source_high, source_low] = self.source_id.to_be_bytes();
        [
            version_and_acks,
            self.service,
            self.subservice,
            source_high,
            source_low,
        ]
    }

    /// Relit un en-tête à partir de ses octets.
    pub fn decode(bytes: &[u8; TELECOMMAND_HEADER_LEN]) -> Result<Self, DecodeError> {
        if bytes[0] >> 4 != PUS_VERSION {
            return Err(DecodeError::UnsupportedVersion);
        }

        Ok(TelecommandHeader {
            acks: Acks {
                acceptance: bytes[0] & ACK_ACCEPTANCE != 0,
                start: bytes[0] & ACK_START != 0,
                progress: bytes[0] & ACK_PROGRESS != 0,
                completion: bytes[0] & ACK_COMPLETION != 0,
            },
            service: bytes[1],
            subservice: bytes[2],
            source_id: u16::from_be_bytes([bytes[3], bytes[4]]),
        })
    }
}

impl TelemetryHeader {
    /// Convertit l'en-tête en octets.
    pub fn encode(&self) -> [u8; TELEMETRY_HEADER_LEN] {
        let mut bytes = [0; TELEMETRY_HEADER_LEN];
        // Version (4 bits), état de l'horloge (4, toujours 0).
        bytes[0] = PUS_VERSION << 4;
        bytes[1] = self.service;
        bytes[2] = self.subservice;
        bytes[3..5].copy_from_slice(&self.message_count.to_be_bytes());
        bytes[5..7].copy_from_slice(&self.destination_id.to_be_bytes());
        bytes[7..].copy_from_slice(&self.time.encode());
        bytes
    }

    /// Relit un en-tête à partir de ses octets.
    pub fn decode(bytes: &[u8; TELEMETRY_HEADER_LEN]) -> Result<Self, DecodeError> {
        if bytes[0] >> 4 != PUS_VERSION {
            return Err(DecodeError::UnsupportedVersion);
        }

        Ok(TelemetryHeader {
            service: bytes[1],
            subservice: bytes[2],
            message_count: u16::from_be_bytes([bytes[3], bytes[4]]),
            destination_id: u16::from_be_bytes([bytes[5], bytes[6]]),
            time: Time::decode(&[
                bytes[7], bytes[8], bytes[9], bytes[10], bytes[11], bytes[12],
            ]),
        })
    }
}

#[cfg(test)]
mod tests;
