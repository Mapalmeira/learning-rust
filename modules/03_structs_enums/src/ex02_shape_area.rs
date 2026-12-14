use std::f64::consts::PI;

/// A geometric shape. Each variant stores the data that only that shape needs.
#[derive(Debug, Clone, PartialEq)]
pub enum Shape {
    Circle { radius: f64 },
    Rectangle { width: f64, height: f64 },
    Triangle { base: f64, height: f64 },
}

/// Exercise 2. Returns the area of `shape`.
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

    #[test_guard::test]
    fn circle_area() {
        assert_close(area(&Shape::Circle { radius: 2.0 }), 4.0 * PI);
    }

    #[test_guard::test]
    fn rectangle_shape_area() {
        assert_close(
            area(&Shape::Rectangle {
                width: 2.0,
                height: 5.0,
            }),
            10.0,
        );
    }

    #[test_guard::test]
    fn triangle_area() {
        assert_close(
            area(&Shape::Triangle {
                base: 4.0,
                height: 3.0,
            }),
            6.0,
        );
    }

    #[test_guard::test]
    fn circle_area_is_proportional_to_the_square_of_the_radius() {
        assert_close(area(&Shape::Circle { radius: 3.0 }), 9.0 * PI);
        assert_close(area(&Shape::Circle { radius: 0.5 }), 0.25 * PI);
    }

    #[test_guard::test]
    fn circle_of_radius_zero_has_no_area() {
        assert_close(area(&Shape::Circle { radius: 0.0 }), 0.0);
    }

    #[test_guard::test]
    fn rectangle_shape_area_does_not_depend_on_the_side_order() {
        let wide = area(&Shape::Rectangle {
            width: 7.0,
            height: 2.0,
        });
        let tall = area(&Shape::Rectangle {
            width: 2.0,
            height: 7.0,
        });
        assert_close(wide, 14.0);
        assert_close(tall, 14.0);
    }

    #[test_guard::test]
    fn triangle_area_is_half_of_base_times_height() {
        assert_close(
            area(&Shape::Triangle {
                base: 5.0,
                height: 5.0,
            }),
            12.5,
        );
    }

    #[test_guard::test]
    fn shapes_with_a_zero_side_have_no_area() {
        assert_close(
            area(&Shape::Rectangle {
                width: 0.0,
                height: 4.0,
            }),
            0.0,
        );
        assert_close(
            area(&Shape::Triangle {
                base: 4.0,
                height: 0.0,
            }),
            0.0,
        );
    }

    #[test_guard::test]
    fn shape_area_does_not_consume_the_shape() {
        let shape = Shape::Circle { radius: 1.0 };
        area(&shape);
        assert_eq!(shape, Shape::Circle { radius: 1.0 });
    }
}
