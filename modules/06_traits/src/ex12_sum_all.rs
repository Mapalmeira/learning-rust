use std::ops::Add;

/// Exercise 12. Adds up the elements of `items` for any type that supports `+`, starting from `T::default()`. The sum fits in `T`.
pub fn sum_all<T: Add<Output = T> + Copy + Default>(items: &[T]) -> T {
    todo!()
}

/// A duration in whole minutes. It derives `Default` (zero minutes) and implements `Add`,
/// so it works with `sum_all` without any change to that function.
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub struct Minutes(pub u32);

impl Add for Minutes {
    type Output = Minutes;

    fn add(self, other: Minutes) -> Minutes {
        Minutes(self.0 + other.0)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A type whose default value is not the neutral element of the addition.
    #[derive(Debug, Clone, Copy, PartialEq)]
    struct Offset(i32);

    impl Default for Offset {
        fn default() -> Self {
            Offset(100)
        }
    }

    impl Add for Offset {
        type Output = Offset;

        fn add(self, other: Offset) -> Offset {
            Offset(self.0 + other.0)
        }
    }

    #[derive(Debug, Clone, Copy, Default, PartialEq)]
    struct Point3 {
        x: i32,
        y: i32,
        z: i32,
    }

    impl Add for Point3 {
        type Output = Point3;

        fn add(self, other: Point3) -> Point3 {
            Point3 {
                x: self.x + other.x,
                y: self.y + other.y,
                z: self.z + other.z,
            }
        }
    }

    #[test_guard::test]
    fn sum_of_integers() {
        assert_eq!(sum_all(&[1, 2, 3]), 6);
    }

    #[test_guard::test]
    fn sum_of_floats() {
        assert_eq!(sum_all(&[0.5, 0.25]), 0.75);
    }

    #[test_guard::test]
    fn sum_of_a_custom_type() {
        assert_eq!(sum_all(&[Minutes(30), Minutes(45)]), Minutes(75));
    }

    #[test_guard::test]
    fn sum_of_nothing_is_the_default() {
        assert_eq!(sum_all::<Minutes>(&[]), Minutes(0));
    }

    #[test_guard::test]
    fn sum_of_nothing_is_zero_for_numbers() {
        assert_eq!(sum_all::<i32>(&[]), 0);
        assert_eq!(sum_all::<f64>(&[]), 0.0);
        assert_eq!(sum_all::<u8>(&[]), 0);
    }

    #[test_guard::test]
    fn sum_of_a_single_element() {
        assert_eq!(sum_all(&[42]), 42);
        assert_eq!(sum_all(&[Minutes(7)]), Minutes(7));
    }

    #[test_guard::test]
    fn sum_of_negative_numbers() {
        assert_eq!(sum_all(&[-1, -2, -3]), -6);
        assert_eq!(sum_all(&[5, -5]), 0);
    }

    #[test_guard::test]
    fn sum_includes_the_first_and_the_last_element() {
        assert_eq!(sum_all(&[1000, 10, 1]), 1011);
    }

    #[test_guard::test]
    fn sum_of_other_integer_types() {
        assert_eq!(sum_all(&[200u8, 55]), 255u8);
        assert_eq!(sum_all(&[1u64 << 40, 1u64 << 40]), 1u64 << 41);
        assert_eq!(sum_all(&[i64::MAX - 1, 1]), i64::MAX);
        assert_eq!(sum_all(&[1i128 << 100, 1]), (1i128 << 100) + 1);
    }

    #[test_guard::test]
    fn sum_of_negative_floats() {
        assert_eq!(sum_all(&[-0.5, -0.25, 1.0]), 0.25);
    }

    #[test_guard::test]
    fn sum_of_a_user_defined_struct() {
        let points = [
            Point3 { x: 1, y: 2, z: 3 },
            Point3 {
                x: 10,
                y: 20,
                z: 30,
            },
        ];
        assert_eq!(
            sum_all(&points),
            Point3 {
                x: 11,
                y: 22,
                z: 33
            }
        );
    }

    #[test_guard::test]
    fn sum_starts_from_the_default_value() {
        assert_eq!(sum_all::<Offset>(&[]), Offset(100));
        assert_eq!(sum_all(&[Offset(1)]), Offset(101));
        assert_eq!(sum_all(&[Offset(1), Offset(2)]), Offset(103));
    }

    #[test_guard::test]
    fn sum_of_a_long_slice() {
        let items: Vec<u64> = (1..=1000).collect();
        assert_eq!(sum_all(&items), 500_500);
    }

    #[test_guard::test]
    fn sum_does_not_modify_the_slice() {
        let items = [Minutes(1), Minutes(2)];
        sum_all(&items);
        assert_eq!(items, [Minutes(1), Minutes(2)]);
    }
}
