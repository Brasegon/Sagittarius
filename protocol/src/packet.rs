use crate::space_packet::{self, HEADER_LEN, Header, PacketType};

/// Paquet complet : en-tête primaire et données.
///
/// Le paquet emprunte ses données au lieu de les copier : il ne peut pas vivre
/// plus longtemps que le tampon qui les contient.
///
/// # Examples
///
/// ```
/// use protocol::packet::Packet;
/// use protocol::space_packet::PacketType;
///
/// let packet = Packet::new(PacketType::Telecommand, 0x001, 1, &[0x01]);
///
/// let mut buffer = [0; 64];
/// let len = packet.encode(&mut buffer).unwrap();
/// assert_eq!(buffer[..len], [0x10, 0x01, 0xC0, 0x01, 0x00, 0x00, 0x01]);
/// assert_eq!(Packet::decode(&buffer[..len]), Ok(packet));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Packet<'a> {
    /// En-tête primaire.
    pub header: Header,
    /// Données transportées, sans interprétation de leur contenu.
    pub data: &'a [u8],
}

/// Paquet impossible à encoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// Une valeur ne tient pas dans l'en-tête, ou les données sont vides ou trop longues.
    Header(space_packet::EncodeError),
    /// Le tampon est plus petit que le paquet.
    BufferTooSmall,
}

/// Paquet reçu refusé.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// L'en-tête n'est pas pris en charge.
    Header(space_packet::DecodeError),
    /// Le nombre d'octets reçus ne correspond pas à la taille annoncée.
    WrongLength,
}

impl<'a> Packet<'a> {
    /// Crée un paquet sans en-tête secondaire. `data_len` est déduit des données.
    ///
    /// Les valeurs ne sont pas contrôlées ici, mais par [`Packet::encode`].
    pub fn new(packet_type: PacketType, apid: u16, sequence_count: u16, data: &'a [u8]) -> Self {
        Packet {
            header: Header {
                packet_type,
                has_secondary_header: false,
                apid,
                sequence_count,
                data_len: data.len(),
            },
            data,
        }
    }

    /// Écrit le paquet au début du tampon et renvoie le nombre d'octets écrits.
    ///
    /// La taille annoncée est toujours celle de `data`, quelle que soit la valeur
    /// de `header.data_len`.
    ///
    /// # Errors
    ///
    /// - [`EncodeError::Header`] si l'APID ou le numéro du paquet est trop grand, ou si
    ///   les données sont vides ou trop longues.
    /// - [`EncodeError::BufferTooSmall`] si le paquet ne tient pas dans le tampon.
    ///
    /// En cas d'erreur, le tampon n'est pas modifié.
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, EncodeError> {
        // La taille annoncée est toujours celle des données, même si `header` a été modifié.
        let header = Header {
            data_len: self.data.len(),
            ..self.header
        };
        let header_bytes = header.encode().map_err(EncodeError::Header)?;

        let packet_len = HEADER_LEN + self.data.len();
        if buffer.len() < packet_len {
            return Err(EncodeError::BufferTooSmall);
        }

        buffer[..HEADER_LEN].copy_from_slice(&header_bytes);
        buffer[HEADER_LEN..packet_len].copy_from_slice(self.data);
        Ok(packet_len)
    }

    /// Relit un paquet complet. Les données ne sont pas copiées.
    ///
    /// `bytes` doit contenir un seul paquet, sans octet supplémentaire.
    ///
    /// # Errors
    ///
    /// - [`DecodeError::Header`] si l'en-tête n'est pas pris en charge.
    /// - [`DecodeError::WrongLength`] s'il manque des octets ou s'il y en a trop.
    pub fn decode(bytes: &'a [u8]) -> Result<Self, DecodeError> {
        let (header_bytes, data) = bytes
            .split_first_chunk::<HEADER_LEN>()
            .ok_or(DecodeError::WrongLength)?;
        let header = Header::decode(header_bytes).map_err(DecodeError::Header)?;

        if data.len() != header.data_len {
            return Err(DecodeError::WrongLength);
        }
        Ok(Packet { header, data })
    }
}

#[cfg(test)]
mod tests;
