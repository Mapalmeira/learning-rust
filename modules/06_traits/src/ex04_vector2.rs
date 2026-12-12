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

    #[test]
    fn vectors_add_coordinatewise() {
        let sum = Vector2 { x: 1.0, y: 2.0 } + Vector2 { x: 3.0, y: 4.0 };
        assert_eq!(sum, Vector2 { x: 4.0, y: 6.0 });
    }

    #[test]
    fn vector_scales_by_a_number() {
        let scaled = Vector2 { x: 1.0, y: -2.0 } * 3.0;
        assert_eq!(scaled, Vector2 { x: 3.0, y: -6.0 });
    }
}
