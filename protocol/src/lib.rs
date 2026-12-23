//! Formats d'échange du rover Sagittarius.
//!
//! Cette bibliothèque convertit les messages en octets et inversement. Elle ne
//! prend aucune décision et n'accède à aucun périphérique.

#![no_std]

/// En-tête primaire des Space Packets CCSDS, échangés entre le sol et le bord.
pub mod space_packet;

/// En-têtes secondaires PUS (ECSS-E-ST-70-41C), placés juste après l'en-tête primaire.
pub mod pus;

/// CRC-16 placé à la fin de chaque paquet pour repérer les octets abîmés.
pub mod crc;

/// Heure des télémétries, au format CUC (CCSDS 301.0-B-4).
pub mod time;

/// Paquets complets échangés avec le sol : en-têtes, données et CRC.
pub mod packet;

/// Trames échangées entre les cartes sur le bus CAN.
pub mod can;
