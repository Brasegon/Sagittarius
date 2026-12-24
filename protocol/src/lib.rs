//! Formats d'échange du rover Sagittarius.
//!
//! Cette bibliothèque convertit les messages en octets et inversement. Elle ne
//! prend aucune décision et n'accède à aucun périphérique.
//!
//! Chaque module s'appuie sur le précédent : [`space_packet`] pour l'en-tête,
//! [`packet`] pour le paquet complet, [`command`] pour le sens des données.
//!
//! Envoi d'un ping par le sol, puis lecture par le rover :
//!
//! ```
//! use protocol::command::Command;
//! use protocol::packet::Packet;
//! use protocol::space_packet::PacketType;
//!
//! // Sol : la commande devient des données, puis un paquet.
//! let mut data = [0; 16];
//! let data_len = Command::Ping.encode(&mut data).unwrap();
//! let packet = Packet::new(PacketType::Telecommand, 0x001, 1, &data[..data_len]);
//!
//! let mut buffer = [0; 64];
//! let len = packet.encode(&mut buffer).unwrap();
//! assert_eq!(buffer[..len], [0x10, 0x01, 0xC0, 0x01, 0x00, 0x00, 0x01]);
//!
//! // Rover : le chemin inverse.
//! let received = Packet::decode(&buffer[..len]).unwrap();
//! assert_eq!(Command::decode(received.data), Ok(Command::Ping));
//! ```

#![no_std]

/// En-tête primaire des Space Packets CCSDS, échangés entre le sol et le bord.
pub mod space_packet;

/// Paquets complets : en-tête primaire et données.
pub mod packet;

/// Commandes envoyées par le sol au rover.
pub mod command;
