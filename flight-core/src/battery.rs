/// Valeur provisoire : suppose une LiPo 2 cellules, à ajuster selon la batterie choisie.
const BATTERY_CRITICAL_MV: u16 = 6600;
const MAX_CHECK_BATTERY_CRITICAL: u8 = 3;


#[derive(Debug, PartialEq, Eq, Default)]
pub struct Battery {
    /// `None` tant qu'aucune mesure n'a été reçue.
    last_voltage_mv: Option<u16>,
    count_low_voltage: u8,
    is_critical: bool,
}

impl Battery {
    pub fn new() -> Self {
        Battery {
            last_voltage_mv: None,
            count_low_voltage: 0,
            is_critical: false,
        }
    }

    /// Mémorise la tension mesurée et compte les mesures basses de suite.
    /// Une seule bonne mesure remet le compteur à zéro.
    pub fn update(&mut self, voltage_mv: u16) {
        self.last_voltage_mv = Some(voltage_mv);

        if voltage_mv <= BATTERY_CRITICAL_MV {
            // `saturating_add` : reste à 255 au lieu de déborder.
            self.count_low_voltage = self.count_low_voltage.saturating_add(1);
        } else {
            self.count_low_voltage = 0;
        }

        self.is_critical = self.count_low_voltage >= MAX_CHECK_BATTERY_CRITICAL;
    }

    /// `true` après `MAX_CHECK_BATTERY_CRITICAL` mesures basses de suite.
    /// Sans aucune mesure, renvoie `false` : on ne sait pas encore.
    pub fn is_voltage_critical(&self) -> bool {
        self.is_critical
    }
}

#[cfg(test)]
mod tests;
