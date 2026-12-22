use super::*;

const LOW_MV: u16 = BATTERY_CRITICAL_MV;
const GOOD_MV: u16 = BATTERY_CRITICAL_MV + 1;

fn update_times(battery: &mut Battery, voltage_mv: u16, times: u16) {
    for _ in 0..times {
        battery.update(voltage_mv);
    }
}

#[test]
fn not_critical_without_measure() {
    assert!(!Battery::new().is_voltage_critical());
}

#[test]
fn critical_only_after_enough_low_measures() {
    let mut battery = Battery::new();
    let max = u16::from(MAX_CHECK_BATTERY_CRITICAL);

    update_times(&mut battery, LOW_MV, max - 1);
    assert!(!battery.is_voltage_critical());

    battery.update(LOW_MV);
    assert!(battery.is_voltage_critical());
}

#[test]
fn just_above_threshold_is_never_critical() {
    let mut battery = Battery::new();
    update_times(&mut battery, GOOD_MV, 10);
    assert!(!battery.is_voltage_critical());
}

#[test]
fn reading_does_not_count_as_a_measure() {
    let mut battery = Battery::new();
    battery.update(LOW_MV);
    for _ in 0..10 {
        assert!(!battery.is_voltage_critical());
    }
}

#[test]
fn good_measure_resets_the_count() {
    let mut battery = Battery::new();
    let max = u16::from(MAX_CHECK_BATTERY_CRITICAL);

    update_times(&mut battery, LOW_MV, max - 1);
    battery.update(GOOD_MV);
    update_times(&mut battery, LOW_MV, max - 1);
    assert!(!battery.is_voltage_critical());
}

#[test]
fn no_longer_critical_after_a_good_measure() {
    let mut battery = Battery::new();
    update_times(&mut battery, LOW_MV, 10);
    assert!(battery.is_voltage_critical());

    battery.update(GOOD_MV);
    assert!(!battery.is_voltage_critical());
}

/// Le compteur est un `u8` : il ne doit pas déborder après 255 mesures.
#[test]
fn count_does_not_overflow() {
    let mut battery = Battery::new();
    update_times(&mut battery, LOW_MV, 300);
    assert!(battery.is_voltage_critical());
}
