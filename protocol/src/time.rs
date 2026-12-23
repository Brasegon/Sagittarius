//! ```
//! use core::time::Duration;
//! use protocol::time::Time;
//!
//! let time = Time::from_duration(Duration::from_millis(10_500)).unwrap();
//! assert_eq!(time.encode(), [0x00, 0x00, 0x00, 0x0A, 0x80, 0x00]);
//! assert_eq!(Time::decode(&time.encode()), time);
//! ```

use core::time::Duration;

/// Taille de l'heure, en octets.
pub const TIME_LEN: usize = 6;

const FRACTIONS_PER_SECOND: u64 = 1 << 16;
const NANOS_PER_SECOND: u64 = 1_000_000_000;

/// Temps écoulé depuis le 1er janvier 1970 à 0 h UTC, comme l'heure Unix.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct Time {
    /// Secondes entières.
    pub seconds: u32,
    /// Reste, en 65 536es de seconde : 32 768 vaut une demi-seconde.
    pub fraction: u16,
}

impl Time {
    /// Convertit la durée écoulée depuis 1970, arrondie à la fraction inférieure.
    ///
    /// Renvoie `None` au-delà de 2³² secondes, atteintes en 2106.
    pub fn from_duration(since_1970: Duration) -> Option<Self> {
        let seconds = u32::try_from(since_1970.as_secs()).ok()?;
        let nanos = u64::from(since_1970.subsec_nanos());
        // Toujours inférieur à 65 536, car il reste moins d'une seconde.
        let fraction = (nanos * FRACTIONS_PER_SECOND / NANOS_PER_SECOND) as u16;
        Some(Time { seconds, fraction })
    }

    /// Convertit l'heure en octets.
    pub fn encode(&self) -> [u8; TIME_LEN] {
        let mut bytes = [0; TIME_LEN];
        bytes[..4].copy_from_slice(&self.seconds.to_be_bytes());
        bytes[4..].copy_from_slice(&self.fraction.to_be_bytes());
        bytes
    }

    /// Relit une heure à partir de ses octets.
    pub fn decode(bytes: &[u8; TIME_LEN]) -> Self {
        Time {
            seconds: u32::from_be_bytes([bytes[0], bytes[1], bytes[2], bytes[3]]),
            fraction: u16::from_be_bytes([bytes[4], bytes[5]]),
        }
    }
}

#[cfg(test)]
mod tests;
