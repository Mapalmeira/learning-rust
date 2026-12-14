/// The three states of a traffic light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrafficLight {
    Red,
    Yellow,
    Green,
}

impl TrafficLight {
    /// Exercise 7a. Returns the light that follows this one: red, then green, then yellow, then red again.
    pub fn next(self) -> TrafficLight {
        todo!()
    }

    /// Exercise 7b. Returns how many seconds the light stays on: red 30, yellow 5, green 25.
    pub fn duration_secs(&self) -> u32 {
        todo!()
    }
}

/// Exercise 7c. Returns how many seconds a full cycle takes, starting from any light.
pub fn cycle_secs(start: TrafficLight) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn lights_follow_the_cycle() {
        let red = TrafficLight::Red;
        assert_eq!(
            (red.next(), red.next().next(), red.next().next().next()),
            (TrafficLight::Green, TrafficLight::Yellow, TrafficLight::Red)
        );
    }

    #[test_guard::test]
    fn lights_have_durations() {
        assert_eq!(
            [TrafficLight::Red, TrafficLight::Yellow, TrafficLight::Green]
                .map(|l| l.duration_secs()),
            [30, 5, 25]
        );
    }

    #[test_guard::test]
    fn cycle_is_the_same_from_any_light() {
        assert_eq!(
            (
                cycle_secs(TrafficLight::Red),
                cycle_secs(TrafficLight::Yellow)
            ),
            (60, 60)
        );
    }

    #[test_guard::test]
    fn yellow_is_followed_by_red() {
        assert!(matches!(TrafficLight::Yellow.next(), TrafficLight::Red));
    }

    #[test_guard::test]
    fn green_is_followed_by_yellow() {
        assert!(matches!(TrafficLight::Green.next(), TrafficLight::Yellow));
    }

    #[test_guard::test]
    fn red_is_followed_by_green() {
        assert!(matches!(TrafficLight::Red.next(), TrafficLight::Green));
    }

    #[test_guard::test]
    fn three_steps_return_to_the_starting_light() {
        for start in [TrafficLight::Red, TrafficLight::Yellow, TrafficLight::Green] {
            let after = start.next().next().next();
            assert_eq!(after, start, "three steps from {start:?}");
        }
    }

    #[test_guard::test]
    fn each_step_changes_the_light() {
        for start in [TrafficLight::Red, TrafficLight::Yellow, TrafficLight::Green] {
            assert_ne!(start.next(), start, "one step from {start:?}");
            assert_ne!(start.next().next(), start, "two steps from {start:?}");
        }
    }

    #[test_guard::test]
    fn red_lasts_thirty_seconds() {
        assert_eq!(TrafficLight::Red.duration_secs(), 30);
    }

    #[test_guard::test]
    fn yellow_lasts_five_seconds() {
        assert_eq!(TrafficLight::Yellow.duration_secs(), 5);
    }

    #[test_guard::test]
    fn green_lasts_twenty_five_seconds() {
        assert_eq!(TrafficLight::Green.duration_secs(), 25);
    }

    #[test_guard::test]
    fn cycle_from_green_takes_a_full_cycle() {
        assert_eq!(cycle_secs(TrafficLight::Green), 60);
    }

    #[test_guard::test]
    fn cycle_does_not_consume_or_change_the_start_light() {
        let start = TrafficLight::Yellow;
        cycle_secs(start);
        assert_eq!(start, TrafficLight::Yellow);
    }
}
