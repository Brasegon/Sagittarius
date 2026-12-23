//! ```
//! use protocol::packet::Telecommand;
//!
//! // Ping envoyé par le sol.
//! let received = [
//!     0x18, 0x42, 0xC0, 0x01, 0x00, 0x06, 0x2F, 0x11, 0x01, 0x00, 0x00, 0x92, 0x1B,
//! ];
//!
//! let ping = Telecommand::decode(&received).unwrap();
//! assert_eq!(ping.apid, 0x042);
//! assert_eq!((ping.header.service, ping.header.subservice), (17, 1));
//! assert!(ping.data.is_empty());
//! ```

use crate::crc::{CRC_LEN, crc16};
use crate::pus::{
    self, TELECOMMAND_HEADER_LEN, TELEMETRY_HEADER_LEN, TelecommandHeader, TelemetryHeader,
};
use crate::space_packet::{self, HEADER_LEN, Header, MAX_APID, PacketType};

/// APID des paquets d'heure (ECSS-E-ST-70-41C, clause 6.9.4), non utilisables ici.
const TIME_APID: u16 = 0;
/// APID des paquets de remplissage (CCSDS 133.0-B-2, clause 4.1.3.3.4.4).
const IDLE_APID: u16 = MAX_APID;

/// Commande du sol vers le bord.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Telecommand<'a> {
    /// Application destinataire.
    pub apid: u16,
    /// Numéro du paquet.
    pub sequence_count: u16,
    /// Service demandé.
    pub header: TelecommandHeader,
    /// Données propres au service.
    pub data: &'a [u8],
}

/// Compte rendu du bord vers le sol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Telemetry<'a> {
    /// Application émettrice.
    pub apid: u16,
    /// Numéro du paquet.
    pub sequence_count: u16,
    /// Type de compte rendu et heure.
    pub header: TelemetryHeader,
    /// Données propres au service.
    pub data: &'a [u8],
}

/// Paquet impossible à encoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// Une valeur ne tient pas dans l'en-tête primaire.
    Header(space_packet::EncodeError),
    /// L'APID est réservé par les normes à un autre usage.
    ReservedApid,
    /// Le tampon est plus petit que le paquet.
    BufferTooSmall,
}

/// Paquet reçu refusé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// L'en-tête primaire n'est pas pris en charge.
    Header(space_packet::DecodeError),
    /// La taille reçue ne correspond pas à celle annoncée, ou est trop petite.
    WrongLength,
    /// Le paquet a été abîmé pendant le transport.
    WrongCrc,
    /// Télémétrie reçue à la place d'une télécommande, ou l'inverse.
    WrongType,
    /// Le paquet ne contient pas d'en-tête PUS.
    NoSecondaryHeader,
    /// L'en-tête PUS n'est pas pris en charge.
    Pus(pus::DecodeError),
}

impl<'a> Telecommand<'a> {
    /// Écrit le paquet au début du tampon et renvoie sa taille.
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, EncodeError> {
        write(
            buffer,
            PacketType::Telecommand,
            self.apid,
            self.sequence_count,
            &self.header.encode(),
            self.data,
        )
    }

    /// Vérifie et relit un paquet complet, CRC compris.
    pub fn decode(bytes: &'a [u8]) -> Result<Self, DecodeError> {
        let (primary, content) = read(bytes, PacketType::Telecommand)?;
        let (header, data) = content
            .split_first_chunk::<TELECOMMAND_HEADER_LEN>()
            .ok_or(DecodeError::WrongLength)?;
        Ok(Telecommand {
            apid: primary.apid,
            sequence_count: primary.sequence_count,
            header: TelecommandHeader::decode(header).map_err(DecodeError::Pus)?,
            data,
        })
    }
}

impl<'a> Telemetry<'a> {
    /// Écrit le paquet au début du tampon et renvoie sa taille.
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, EncodeError> {
        write(
            buffer,
            PacketType::Telemetry,
            self.apid,
            self.sequence_count,
            &self.header.encode(),
            self.data,
        )
    }

    /// Vérifie et relit un paquet complet, CRC compris.
    pub fn decode(bytes: &'a [u8]) -> Result<Self, DecodeError> {
        let (primary, content) = read(bytes, PacketType::Telemetry)?;
        let (header, data) = content
            .split_first_chunk::<TELEMETRY_HEADER_LEN>()
            .ok_or(DecodeError::WrongLength)?;
        Ok(Telemetry {
            apid: primary.apid,
            sequence_count: primary.sequence_count,
            header: TelemetryHeader::decode(header).map_err(DecodeError::Pus)?,
            data,
        })
    }
}

fn write(
    buffer: &mut [u8],
    packet_type: PacketType,
    apid: u16,
    sequence_count: u16,
    secondary_header: &[u8],
    data: &[u8],
) -> Result<usize, EncodeError> {
    if apid == TIME_APID || apid == IDLE_APID {
        return Err(EncodeError::ReservedApid);
    }
    let primary_header = Header {
        packet_type,
        has_secondary_header: true,
        apid,
        sequence_count,
        data_len: secondary_header.len() + data.len() + CRC_LEN,
    };
    let primary_bytes = primary_header.encode().map_err(EncodeError::Header)?;

    let packet_len = HEADER_LEN + primary_header.data_len;
    let packet = buffer
        .get_mut(..packet_len)
        .ok_or(EncodeError::BufferTooSmall)?;
    let data_start = HEADER_LEN + secondary_header.len();
    let crc_start = data_start + data.len();
    packet[..HEADER_LEN].copy_from_slice(&primary_bytes);
    packet[HEADER_LEN..data_start].copy_from_slice(secondary_header);
    packet[data_start..crc_start].copy_from_slice(data);
    let crc = crc16(&packet[..crc_start]);
    packet[crc_start..].copy_from_slice(&crc.to_be_bytes());
    Ok(packet_len)
}

/// Contrôle le paquet, puis renvoie son en-tête primaire et ce qui le suit, sans le CRC.
fn read(bytes: &[u8], expected_type: PacketType) -> Result<(Header, &[u8]), DecodeError> {
    let (header, rest) = bytes
        .split_first_chunk::<HEADER_LEN>()
        .ok_or(DecodeError::WrongLength)?;
    let header = Header::decode(header).map_err(DecodeError::Header)?;
    if rest.len() != header.data_len {
        return Err(DecodeError::WrongLength);
    }
    let (content, _crc) = rest
        .split_last_chunk::<CRC_LEN>()
        .ok_or(DecodeError::WrongLength)?;
    // Sur un paquet intact, CRC compris, le calcul donne 0.
    if crc16(bytes) != 0 {
        return Err(DecodeError::WrongCrc);
    }
    if header.packet_type != expected_type {
        return Err(DecodeError::WrongType);
    }
    if !header.has_secondary_header {
        return Err(DecodeError::NoSecondaryHeader);
    }
    Ok((header, content))
}

#[cfg(test)]
mod tests;
