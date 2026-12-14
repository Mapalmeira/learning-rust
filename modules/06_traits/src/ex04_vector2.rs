use std::ops::{Add, Mul};

/// A two-dimensional vector.
#[derive(Debug, Clone, Copy, PartialEq)]
pub struct Vector2 {
    pub x: f64,
    pub y: f64,
}

/// Exercise 4a. `a + b` adds the coordinates one by one.
impl Add for Vector2 {
    type Output = Vector2;

    fn add(self, other: Vector2) -> Vector2 {
        todo!()
    }
}

/// Exercise 4b. `vector * k` multiplies both coordinates by the number `k`.
impl Mul<f64> for Vector2 {
    type Output = Vector2;

    fn mul(self, factor: f64) -> Vector2 {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn v(x: f64, y: f64) -> Vector2 {
        Vector2 { x, y }
    }

    #[test_guard::test]
    fn vectors_add_coordinatewise() {
        let sum = Vector2 { x: 1.0, y: 2.0 } + Vector2 { x: 3.0, y: 4.0 };
        assert_eq!(sum, Vector2 { x: 4.0, y: 6.0 });
    }

    #[test_guard::test]
    fn vector_scales_by_a_number() {
        let scaled = Vector2 { x: 1.0, y: -2.0 } * 3.0;
        assert_eq!(scaled, Vector2 { x: 3.0, y: -6.0 });
    }

    #[test_guard::test]
    fn addition_keeps_each_coordinate_separate() {
        assert_eq!(v(1.0, 0.0) + v(0.0, 1.0), v(1.0, 1.0));
        assert_eq!(v(10.0, 20.0) + v(1.0, 2.0), v(11.0, 22.0));
    }

    #[test_guard::test]
    fn adding_the_zero_vector_changes_nothing() {
        assert_eq!(v(3.0, -4.0) + v(0.0, 0.0), v(3.0, -4.0));
        assert_eq!(v(0.0, 0.0) + v(3.0, -4.0), v(3.0, -4.0));
    }

    #[test_guard::test]
    fn addition_is_commutative() {
        let (a, b) = (v(1.0, 2.0), v(-5.0, 7.0));
        assert_eq!(a + b, b + a);
    }

    #[test_guard::test]
    fn addition_is_associative_on_exact_values() {
        let (a, b, c) = (v(1.0, 2.0), v(3.0, -4.0), v(-5.0, 6.0));
        assert_eq!((a + b) + c, a + (b + c));
    }

    #[test_guard::test]
    fn adding_the_opposite_gives_the_zero_vector() {
        assert_eq!(v(2.0, -3.0) + v(-2.0, 3.0), v(0.0, 0.0));
    }

    #[test_guard::test]
    fn scaling_changes_both_coordinates() {
        assert_eq!(v(2.0, 3.0) * 4.0, v(8.0, 12.0));
    }

    #[test_guard::test]
    fn scaling_by_one_changes_nothing() {
        assert_eq!(v(2.5, -3.5) * 1.0, v(2.5, -3.5));
    }

    #[test_guard::test]
    fn scaling_by_zero_gives_the_zero_vector() {
        assert_eq!(v(2.5, -3.5) * 0.0, v(0.0, 0.0));
    }

    #[test_guard::test]
    fn scaling_by_a_negative_number_flips_the_direction() {
        assert_eq!(v(2.0, -3.0) * -1.0, v(-2.0, 3.0));
    }

    #[test_guard::test]
    fn scaling_by_a_fraction_shrinks_the_vector() {
        assert_eq!(v(2.0, -3.0) * 0.5, v(1.0, -1.5));
    }

    #[test_guard::test]
    fn scaling_by_two_equals_adding_the_vector_to_itself() {
        let a = v(1.5, -7.0);
        assert_eq!(a * 2.0, a + a);
    }

    #[test_guard::test]
    fn scaling_distributes_over_addition_on_exact_values() {
        let (a, b) = (v(1.0, 2.0), v(3.0, -4.0));
        assert_eq!((a + b) * 3.0, a * 3.0 + b * 3.0);
    }
}
