use super::*;

#[test]
fn matches_known_bytes() {
    let time = Time {
        seconds: 0x0102_0304,
        fraction: 0x0506,
    };
    let bytes = [0x01, 0x02, 0x03, 0x04, 0x05, 0x06];
    assert_eq!(time.encode(), bytes);
    assert_eq!(Time::decode(&bytes), time);
}

#[test]
fn converts_a_duration() {
    for (millis, seconds, fraction) in [
        (0, 0, 0),
        (250, 0, 0x4000),
        (500, 0, 0x8000),
        (1_000, 1, 0),
        (61_750, 61, 0xC000),
    ] {
        assert_eq!(
            Time::from_duration(Duration::from_millis(millis)),
            Some(Time { seconds, fraction })
        );
    }
}

#[test]
fn end_of_a_second_does_not_overflow() {
    assert_eq!(
        Time::from_duration(Duration::new(9, 999_999_999)),
        Some(Time {
            seconds: 9,
            fraction: u16::MAX
        })
    );
}

#[test]
fn refuses_a_duration_that_does_not_fit() {
    let largest = u64::from(u32::MAX);
    assert!(Time::from_duration(Duration::from_secs(largest)).is_some());
    assert_eq!(Time::from_duration(Duration::from_secs(largest + 1)), None);
}
