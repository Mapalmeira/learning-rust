use std::f64::consts::PI;

/// A geometric shape. Each variant stores the data that only that shape needs.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

/// Exercise 2. Returns the area of `shape`. Use `match`; the compiler checks that every variant is handled.
///
/// A circle has area `PI * radius * radius` and a triangle has area `base * height / 2`.
pub fn area(shape: &Shape) -> f64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test]
    fn circle_area() {
        assert_close(area(&Shape::Circle { radius: 2.0 }), 4.0 * PI);
    }

    #[test]
    fn rectangle_shape_area() {
        assert_close(
            area(&Shape::Rectangle {
                width: 2.0,
                height: 5.0,
            }),
            10.0,
        );
    }

    #[test]
    fn triangle_area() {
        assert_close(
            area(&Shape::Triangle {
                base: 4.0,
                height: 3.0,
            }),
            6.0,
        );
    }
}
