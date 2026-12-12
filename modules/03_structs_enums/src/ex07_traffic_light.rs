/// The three states of a traffic light.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum TrafficLight {
    Red,
    Yellow,
    Green,
}

impl TrafficLight {
    /// Exercise 7a. Returns the light that follows this one: red, then green, then yellow, then red again.
    ///
    /// `self` is taken by value: `TrafficLight` derives `Copy`, so the caller keeps its own value.
    pub fn next(self) -> TrafficLight {
        todo!()
    }

    /// Exercise 7b. Returns how many seconds the light stays on: red 30, yellow 5, green 25.
    pub fn duration_secs(&self) -> u32 {
        todo!()
    }
}

/// Exercise 7c. Returns how many seconds a full cycle takes, starting from any light.
///
/// Walk through the cycle with `next` until you are back at `start`, adding up the durations.
/// Review of module 1: a `loop` that ends with `break`.
pub fn cycle_secs(start: TrafficLight) -> u32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn lights_follow_the_cycle() {
        let red = TrafficLight::Red;
        assert_eq!(
            (red.next(), red.next().next(), red.next().next().next()),
            (TrafficLight::Green, TrafficLight::Yellow, TrafficLight::Red)
        );
    }

    #[test]
    fn lights_have_durations() {
        assert_eq!(
            [TrafficLight::Red, TrafficLight::Yellow, TrafficLight::Green].map(|l| l.duration_secs()),
            [30, 5, 25]
        );
    }

    #[test]
    fn cycle_is_the_same_from_any_light() {
        assert_eq!(
            (cycle_secs(TrafficLight::Red), cycle_secs(TrafficLight::Yellow)),
            (60, 60)
        );
    }
}
