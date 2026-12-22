use super::*;

// Valeurs extrêmes : ces tests ne dépendent pas du seuil choisi dans `Battery`.
const EMPTY: Measure = Measure::Battery { voltage_mv: 0 };
const FULL: Measure = Measure::Battery {
    voltage_mv: u16::MAX,
};

fn receive_and_check(rover: &mut RoverFlightSystem, measure: Measure, times: u8) {
    for _ in 0..times {
        rover.receive(measure);
        rover.check();
    }
}

#[test]
fn starts_in_boot() {
    assert_eq!(RoverFlightSystem::init().get_status(), State::Boot);
}

#[test]
fn check_without_measure_keeps_the_state() {
    let mut rover = RoverFlightSystem::init();
    rover.check();
    assert_eq!(rover.get_status(), State::Boot);
}

#[test]
fn good_battery_keeps_the_state() {
    let mut rover = RoverFlightSystem::init();
    receive_and_check(&mut rover, FULL, 10);
    assert_eq!(rover.get_status(), State::Boot);
}

#[test]
fn critical_battery_goes_to_safe() {
    let mut rover = RoverFlightSystem::init();
    receive_and_check(&mut rover, EMPTY, 10);
    assert_eq!(rover.get_status(), State::Safe);
}

#[test]
fn stays_in_safe_when_the_voltage_recovers() {
    let mut rover = RoverFlightSystem::init();
    receive_and_check(&mut rover, EMPTY, 10);
    receive_and_check(&mut rover, FULL, 10);
    assert_eq!(rover.get_status(), State::Safe);
}
