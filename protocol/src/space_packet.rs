/// Taille de l'en-tête primaire, en octets.
pub const HEADER_LEN: usize = 6;
/// Nombre maximal d'octets de données dans un paquet.
pub const MAX_DATA_LEN: usize = 65_536;

/// Plus grand APID, sur 11 bits. Les valeurs `0x000` et `0x7FF` sont réservées par les normes.
pub const MAX_APID: u16 = 0x7FF;
/// Plus grand numéro de paquet, sur 14 bits. Le numéro suivant est 0.
pub const MAX_SEQUENCE_COUNT: u16 = 0x3FFF;

/// Version des Space Packets, sur 3 bits : toujours 0.
const VERSION: u16 = 0;

/// Drapeaux de séquence, sur 2 bits, d'un paquet complet et non découpé.
const UNSEGMENTED_FLAG: u16 = 0b11;

/// APID du rover, destinataire des télécommandes et émetteur des télémétries.
pub const ROVER_APID: u16 = 0x001;

/// Sens d'un paquet.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PacketType {
    /// Du rover vers le sol, par exemple une mesure.
    Telemetry = 0,
    /// Du sol vers le rover, par exemple un ping.
    Telecommand = 1,
}

/// En-tête primaire d'un Space Packet, transmis sur [`HEADER_LEN`] octets.
///
/// Chaque groupe de 2 octets est transmis avec l'octet de poids fort en premier :
///
/// | Octets | Contenu |
/// | --- | --- |
/// | 0 et 1 | Version (3 bits), type (1 bit), en-tête secondaire (1 bit), APID (11 bits) |
/// | 2 et 3 | Drapeaux de séquence (2 bits), numéro du paquet (14 bits) |
/// | 4 et 5 | Taille des données, moins un (16 bits) |
///
/// # Examples
///
/// ```
/// use protocol::space_packet::{Header, PacketType};
///
/// let header = Header {
///     packet_type: PacketType::Telecommand,
///     has_secondary_header: false,
///     apid: 0x001,
///     sequence_count: 1,
///     data_len: 5,
/// };
///
/// let bytes = header.encode().unwrap();
/// assert_eq!(bytes, [0x10, 0x01, 0xC0, 0x01, 0x00, 0x04]);
/// assert_eq!(Header::decode(&bytes), Ok(header));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Header {
    /// Sens du paquet, sur 1 bit : 0 pour une télémétrie, 1 pour une télécommande.
    pub packet_type: PacketType,
    /// Indique, sur 1 bit, si les données commencent par un en-tête secondaire,
    /// comme celui défini par la norme PUS.
    pub has_secondary_header: bool,
    /// Identifiant d'application (APID), sur 11 bits : de 0 à 2 047.
    /// Désigne l'application du bord qui émet ou reçoit le paquet.
    pub apid: u16,
    /// Numéro du paquet, sur 14 bits : de 0 à 16 383, puis retour à 0.
    /// Compté séparément pour chaque APID, il permet de détecter les paquets perdus.
    pub sequence_count: u16,
    /// Nombre d'octets qui suivent l'en-tête, de 1 à [`MAX_DATA_LEN`].
    /// Transmis sur 16 bits sous la forme `data_len - 1`.
    pub data_len: usize,
}

/// En-tête impossible à encoder.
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
    /// # Errors
    ///
    /// - [`EncodeError::ApidTooLarge`] si `apid` dépasse [`MAX_APID`].
    /// - [`EncodeError::SequenceCountTooLarge`] si `sequence_count` dépasse
    ///   [`MAX_SEQUENCE_COUNT`].
    /// - [`EncodeError::InvalidDataLen`] si `data_len` vaut 0 ou dépasse [`MAX_DATA_LEN`].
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
        let packet_type = self.packet_type as u16;
        let second_header = self.has_secondary_header as u16;

        let identification = VERSION << 13 | packet_type << 12 | second_header << 11 | self.apid;
        let seq: u16 = UNSEGMENTED_FLAG << 14 | self.sequence_count;
        let data_len = (self.data_len - 1) as u16;

        let identification_bytes = identification.to_be_bytes();
        let seq_bytes = seq.to_be_bytes();
        let data_len_bytes = data_len.to_be_bytes();

        Ok([
            identification_bytes[0],
            identification_bytes[1],
            seq_bytes[0],
            seq_bytes[1],
            data_len_bytes[0],
            data_len_bytes[1],
        ])
    }

    /// Relit un en-tête à partir de ses octets.
    ///
    /// Les APID réservés sont acceptés : il revient à l'appelant de les filtrer.
    ///
    /// # Errors
    ///
    /// - [`DecodeError::UnsupportedVersion`] si la version n'est pas 0.
    /// - [`DecodeError::Segmented`] si le paquet est découpé en plusieurs morceaux.
    pub fn decode(bytes: &[u8; HEADER_LEN]) -> Result<Self, DecodeError> {
        let identification = u16::from_be_bytes([bytes[0], bytes[1]]);
        let seq = u16::from_be_bytes([bytes[2], bytes[3]]);
        let data_len = u16::from_be_bytes([bytes[4], bytes[5]]);

        if identification >> 13 != VERSION {
            return Err(DecodeError::UnsupportedVersion);
        }
        if seq >> 14 != UNSEGMENTED_FLAG {
            return Err(DecodeError::Segmented);
        }

        let packet_type = if identification >> 12 & 1 == 0 {
            PacketType::Telemetry
        } else {
            PacketType::Telecommand
        };

        let has_secondary_header = identification >> 11 & 1 == 1;

        let apid = identification & MAX_APID;

        let sequence_count = seq & MAX_SEQUENCE_COUNT;

        let data_len = data_len as usize + 1;

        Ok(Header {
            packet_type,
            has_secondary_header,
            apid,
            sequence_count,
            data_len,
        })
    }
}

#[cfg(test)]
mod tests;
