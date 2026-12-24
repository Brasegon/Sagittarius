/// Valeur provisoire : suppose une LiPo 2 cellules, à ajuster selon la batterie choisie.
const BATTERY_CRITICAL_MV: u16 = 6600;
/// Nombre de mesures basses de suite avant de juger la batterie critique.
const MAX_CHECK_BATTERY_CRITICAL: u8 = 3;

/// Suivi de la batterie.
#[derive(Debug, PartialEq, Eq, Default)]
pub struct Battery {
    /// Dernière tension reçue, en millivolts. `None` tant qu'aucune mesure n'a été reçue.
    last_voltage_mv: Option<u16>,
    /// Nombre de mesures basses reçues de suite.
    count_low_voltage: u8,
    /// `true` lorsque ce nombre atteint la limite.
    is_critical: bool,
}

impl Battery {
    /// Crée une batterie dont la tension est encore inconnue.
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

    /// `true` après plusieurs mesures basses de suite.
    /// Sans aucune mesure, renvoie `false` : on ne sait pas encore.
    pub fn is_voltage_critical(&self) -> bool {
        self.is_critical
    }
}

#[cfg(test)]
mod tests;
