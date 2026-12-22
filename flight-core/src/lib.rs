//! Logique de décision du rover Sagittarius.
//!
//! Cette bibliothèque reçoit des mesures déjà décodées, détecte les pannes et
//! détermine le mode opérationnel. Elle n'accède à aucun périphérique.
//!
//! ```
//! use flight_core::state::{Measure, RoverFlightSystem, State};
//!
//! let mut rover = RoverFlightSystem::init();
//! rover.receive(Measure::Battery { voltage_mv: 7400 });
//! rover.check();
//!
//! assert_eq!(rover.get_status(), State::Boot);
//! ```

#![no_std]

/// Suivi de la tension et détection de batterie critique.
pub mod battery;
/// Modes opérationnels et système de vol.
pub mod state;
