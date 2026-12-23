//! Formats d'échange du rover Sagittarius.
//!
//! Cette bibliothèque convertit les messages en octets et inversement. Elle ne
//! prend aucune décision et n'accède à aucun périphérique.

#![no_std]

/// En-tête primaire des Space Packets CCSDS, échangés entre le sol et le bord.
pub mod space_packet;
