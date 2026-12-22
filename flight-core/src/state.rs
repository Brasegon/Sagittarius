use crate::battery::Battery;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum State {
    Boot,
    Idle,
    Teleop,
    Autonomous,
    Safe,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Measure {
    Battery { voltage_mv: u16 },
}

#[derive(Debug, PartialEq, Eq)]
pub struct RoverFlightSystem {
    status: State,
    battery: Battery
}

impl RoverFlightSystem {
    pub fn init() -> Self {
        RoverFlightSystem { 
            status: State::Boot,
            battery: Battery::new(),
        }
    }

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
