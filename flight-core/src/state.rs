use crate::battery::Battery;

/// Mode opérationnel du rover.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    /// Démarrage et auto-test.
    Boot,
    /// Attente d'une commande.
    Idle,
    /// Pilotage depuis le sol.
    Teleop,
    /// Exécution autonome de la mission.
    Autonomous,
    /// Repli après une panne, moteurs interdits.
    Safe,
}

/// Mesure transmise au système de vol.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    /// Mesure de la batterie.
    Battery {
        /// Tension, en millivolts.
        voltage_mv: u16,
    },
}

/// État complet du système de vol : mode courant et équipements suivis.
#[derive(Debug, PartialEq, Eq)]
pub struct RoverFlightSystem {
    /// Mode courant.
    status: State,
    /// Suivi de la batterie.
    battery: Battery,
}

impl RoverFlightSystem {
    /// Crée le système en mode [`State::Boot`], sans aucune mesure.
    pub fn init() -> Self {
        RoverFlightSystem {
            status: State::Boot,
            battery: Battery::new(),
        }
    }

    /// Renvoie le mode courant.
    pub fn get_status(&self) -> State {
        self.status
    }

    /// À appeler à chaque mesure reçue : range la valeur, sans rien décider.
    pub fn receive(&mut self, measure: Measure) {
        match measure {
            Measure::Battery { voltage_mv } => self.battery.update(voltage_mv),
        }
    }

    /// À appeler à intervalle régulier : passe en `Safe` si une mesure est critique.
    /// Une mesure redevenue bonne ne fait pas sortir de `Safe`.
    pub fn check(&mut self) {
        if self.battery.is_voltage_critical() {
            self.status = State::Safe;
        }
    }
}

#[cfg(test)]
mod tests;
