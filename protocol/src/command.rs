/// Numéro du ping, transmis dans le premier octet.
const PING: u8 = 0x01;

/// Commande envoyée par le sol au rover.
///
/// Le premier octet est le numéro de la commande. Ses paramètres éventuels suivent.
///
/// | Numéro | Commande | Taille totale |
/// | --- | --- | --- |
/// | `0x01` | [`Command::Ping`] | 1 octet |
///
/// # Examples
///
/// ```
/// use protocol::command::{Command, DecodeError};
///
/// let mut buffer = [0; 16];
/// let len = Command::Ping.encode(&mut buffer).unwrap();
/// assert_eq!(buffer[..len], [0x01]);
///
/// assert_eq!(Command::decode(&buffer[..len]), Ok(Command::Ping));
/// assert_eq!(Command::decode(&[0xFF]), Err(DecodeError::UnknownCommand));
/// ```
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Command {
    /// Test de liaison, sans paramètre.
    Ping,
}

/// Commande impossible à encoder.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// Le tampon est plus petit que la commande.
    BufferTooSmall,
}

/// Commande reçue refusée.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum DecodeError {
    /// Le numéro ne correspond à aucune commande.
    UnknownCommand,
    /// Les données sont vides, ou leur taille n'est pas celle de la commande.
    WrongLength,
}

impl Command {
    /// Écrit la commande au début du tampon et renvoie le nombre d'octets écrits.
    ///
    /// # Errors
    ///
    /// - [`EncodeError::BufferTooSmall`] si la commande ne tient pas dans le tampon.
    pub fn encode(&self, buffer: &mut [u8]) -> Result<usize, EncodeError> {
        let buffer_len = buffer.len();

        if buffer_len == 0 {
            return Err(EncodeError::BufferTooSmall);
        }

        match self {
            Command::Ping => {
                buffer[0] = PING;
                Ok(1)
            }
        }
    }

    /// Relit une commande à partir des données d'un paquet.
    ///
    /// # Errors
    ///
    /// - [`DecodeError::UnknownCommand`] si le numéro ne correspond à aucune commande.
    /// - [`DecodeError::WrongLength`] si les données sont vides, ou si leur taille
    ///   n'est pas celle de la commande.
    pub fn decode(bytes: &[u8]) -> Result<Self, DecodeError> {
        if bytes.is_empty() {
            return Err(DecodeError::WrongLength);
        }

        match bytes[0] {
            PING => {
                if bytes.len() != 1 {
                    return Err(DecodeError::WrongLength);
                }
                Ok(Command::Ping)
            }
            _ => Err(DecodeError::UnknownCommand),
        }
    }
}

#[cfg(test)]
mod tests;
