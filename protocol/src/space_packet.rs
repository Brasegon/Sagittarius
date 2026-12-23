//! ```
//! use protocol::space_packet::{Header, PacketType};
//!
//! let header = Header {
//!     packet_type: PacketType::Telecommand,
//!     has_secondary_header: true,
//!     apid: 0x042,
//!     sequence_count: 1,
//!     data_len: 5,
//! };
//!
//! let bytes = header.encode().unwrap();
//! assert_eq!(bytes, [0x18, 0x42, 0xC0, 0x01, 0x00, 0x04]);
//! assert_eq!(Header::decode(&bytes), Ok(header));
//! ```

/// Taille de l'en-tête primaire, en octets.
pub const HEADER_LEN: usize = 6;

/// L'APID tient sur 11 bits.
pub const MAX_APID: u16 = 0x7FF;
/// Le compteur de séquence tient sur 14 bits.
pub const MAX_SEQUENCE_COUNT: u16 = 0x3FFF;
/// Le champ longueur tient sur 16 bits et contient la taille moins un.
pub const MAX_DATA_LEN: usize = 65_536;

/// Drapeaux de séquence d'un paquet complet, non découpé.
const UNSEGMENTED: u16 = 0b11;

const PROTOCOL_VERSION: u16 = 0;

const COMMAND_TYPE: u16 = 1 << 12;
const SECOND_HEADER: u16 = 1 << 11;

/// Sens du paquet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketType {
    /// Du bord vers le sol.
    Telemetry,
    /// Du sol vers le bord.
    Telecommand,
}

/// En-tête primaire d'un Space Packet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    /// Sens du paquet.
    pub packet_type: PacketType,
    /// `true` si les données commencent par un en-tête secondaire, comme avec PUS.
    pub has_secondary_header: bool,
    /// Identifiant d'application, au maximum [`MAX_APID`].
    pub apid: u16,
    /// Numéro du paquet, au maximum [`MAX_SEQUENCE_COUNT`].
    pub sequence_count: u16,
    /// Nombre d'octets qui suivent l'en-tête, de 1 à [`MAX_DATA_LEN`].
    pub data_len: usize,
}

/// Valeur impossible à représenter dans l'en-tête.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// L'APID dépasse [`MAX_APID`].
    ApidTooLarge,
    /// Le compteur de séquence dépasse [`MAX_SEQUENCE_COUNT`].
    SequenceCountTooLarge,
    /// La taille des données est nulle ou dépasse [`MAX_DATA_LEN`].
    InvalidDataLen,
}

/// En-tête reçu non pris en charge.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// La version n'est pas 0, la seule définie pour un Space Packet.
    UnsupportedVersion,
    /// Le paquet est un morceau d'un ensemble plus grand.
    Segmented,
}

impl Header {
    /// Convertit l'en-tête en octets.
    ///
    /// Une valeur hors limites est refusée plutôt que tronquée.
    pub fn encode(&self) -> Result<[u8; HEADER_LEN], EncodeError> {
        if self.apid > MAX_APID {
            return Err(EncodeError::ApidTooLarge);
        }
        if self.sequence_count > MAX_SEQUENCE_COUNT {
            return Err(EncodeError::SequenceCountTooLarge);
        }
        if self.data_len == 0 || self.data_len > MAX_DATA_LEN {
            return Err(EncodeError::InvalidDataLen);
        }

        // Version (3 bits), type (1), en-tête secondaire (1), APID (11).
        let mut identification = (PROTOCOL_VERSION << 13) | self.apid;
        if self.packet_type == PacketType::Telecommand {
            identification |= COMMAND_TYPE;
        }
        if self.has_secondary_header {
            identification |= SECOND_HEADER;
        }
        // Drapeaux de séquence (2 bits), compteur (14).
        let sequence = (UNSEGMENTED << 14) | self.sequence_count;
        // La norme demande la taille moins un.
        let length = (self.data_len - 1) as u16;

        let [id_high, id_low] = identification.to_be_bytes();
        let [seq_high, seq_low] = sequence.to_be_bytes();
        let [len_high, len_low] = length.to_be_bytes();
        Ok([id_high, id_low, seq_high, seq_low, len_high, len_low])
    }

    /// Relit un en-tête à partir de ses octets.
    pub fn decode(bytes: &[u8; HEADER_LEN]) -> Result<Self, DecodeError> {
        let identification = u16::from_be_bytes([bytes[0], bytes[1]]);
        let sequence = u16::from_be_bytes([bytes[2], bytes[3]]);
        let length = u16::from_be_bytes([bytes[4], bytes[5]]);

        if identification >> 13 != PROTOCOL_VERSION {
            return Err(DecodeError::UnsupportedVersion);
        }
        if sequence >> 14 != UNSEGMENTED {
            return Err(DecodeError::Segmented);
        }

        let packet_type = if identification & COMMAND_TYPE != 0 {
            PacketType::Telecommand
        } else {
            PacketType::Telemetry
        };

        Ok(Header {
            packet_type,
            has_secondary_header: identification & SECOND_HEADER != 0,
            apid: identification & MAX_APID,
            sequence_count: sequence & MAX_SEQUENCE_COUNT,
            data_len: usize::from(length) + 1,
        })
    }
}

#[cfg(test)]
mod tests;
