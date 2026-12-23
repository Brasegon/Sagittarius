//! ```
//! use protocol::crc::crc16;
//!
//! // Ping sans son CRC : en-tête primaire, puis en-tête PUS.
//! let ping = [0x18, 0x42, 0xC0, 0x01, 0x00, 0x06, 0x2F, 0x11, 0x01, 0x00, 0x00];
//! assert_eq!(crc16(&ping), 0x921B);
//!
//! // À la réception, le calcul sur le paquet complet donne 0.
//! let received = [
//!     0x18, 0x42, 0xC0, 0x01, 0x00, 0x06, 0x2F, 0x11, 0x01, 0x00, 0x00, 0x92, 0x1B,
//! ];
//! assert_eq!(crc16(&received), 0);
//! ```

/// Taille du CRC, en octets.
pub const CRC_LEN: usize = 2;

/// Polynôme générateur x¹⁶ + x¹² + x⁵ + 1, sans son terme x¹⁶.
const GENERATOR: u16 = 0x1021;
const INITIAL_VALUE: u16 = 0xFFFF;
const HIGH_BIT: u16 = 1 << 15;

/// Calcule le CRC-16 défini par l'ECSS-E-ST-70-41C, annexe B.1.
///
/// À l'envoi, le calcul porte sur tout le paquet, en-tête primaire compris. Le
/// résultat est ajouté à la fin, octet de poids fort en premier. À la réception,
/// le calcul sur le paquet complet, CRC compris, donne 0 si rien n'est abîmé.
pub fn crc16(bytes: &[u8]) -> u16 {
    let mut crc = INITIAL_VALUE;
    for &byte in bytes {
        crc ^= u16::from(byte) << 8;
        for _ in 0..8 {
            let high_bit_is_set = crc & HIGH_BIT != 0;
            crc <<= 1;
            if high_bit_is_set {
                crc ^= GENERATOR;
            }
        }
    }
    crc
}

#[cfg(test)]
mod tests;
