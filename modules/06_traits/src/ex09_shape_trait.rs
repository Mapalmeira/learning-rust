/// A closed shape. `label` has a default implementation; the other methods must be written by each shape.
pub trait Shape {
    fn area(&self) -> f64;
    fn perimeter(&self) -> f64;

    fn label(&self) -> String {
        "shape".to_string()
    }
}

pub struct Rect {
    pub width: f64,
    pub height: f64,
}

pub struct Triangle {
    pub a: f64,
    pub b: f64,
    pub c: f64,
}

/// Exercise 9a. A rectangle's area is `width * height`; its label is `"rectangle"`.
impl Shape for Rect {
    fn area(&self) -> f64 {
        todo!()
    }

    fn perimeter(&self) -> f64 {
        todo!()
    }

    fn label(&self) -> String {
        todo!()
    }
}

/// Exercise 9b. A triangle with sides `a`, `b`, `c` keeps the default label.
///
/// Its area follows Heron's formula: with `s = (a + b + c) / 2`, the area is `sqrt(s(s-a)(s-b)(s-c))`.
impl Shape for Triangle {
    fn area(&self) -> f64 {
        todo!()
    }

    fn perimeter(&self) -> f64 {
        todo!()
    }
}

/// Exercise 9c. Describes any shape as `<label>: area <area>, perimeter <perimeter>`, with two decimals.
pub fn summary<S: Shape>(shape: &S) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A shape that keeps the default label.
    struct Unit;

    impl Shape for Unit {
        fn area(&self) -> f64 {
            1.0
        }

        fn perimeter(&self) -> f64 {
            4.0
        }
    }

    /// A shape that overrides the label.
    struct Blob;

    impl Shape for Blob {
        fn area(&self) -> f64 {
            2.5
        }

        fn perimeter(&self) -> f64 {
            7.0
        }

        fn label(&self) -> String {
            "blob".to_string()
        }
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test_guard::test]
    fn rectangle_summary() {
        let rect = Rect {
            width: 2.0,
            height: 3.0,
        };
        assert_eq!(summary(&rect), "rectangle: area 6.00, perimeter 10.00");
    }

    #[test_guard::test]
    fn triangle_uses_the_default_label() {
        let triangle = Triangle {
            a: 3.0,
            b: 4.0,
            c: 5.0,
        };
        assert_eq!(summary(&triangle), "shape: area 6.00, perimeter 12.00");
    }

    #[test_guard::test]
    fn rectangle_area_and_perimeter_use_both_sides() {
        let rect = Rect {
            width: 2.0,
            height: 5.0,
        };
        assert_close(rect.area(), 10.0);
        assert_close(rect.perimeter(), 14.0);
    }

    #[test_guard::test]
    fn rectangle_with_equal_sides() {
        let rect = Rect {
            width: 4.0,
            height: 4.0,
        };
        assert_close(rect.area(), 16.0);
        assert_close(rect.perimeter(), 16.0);
    }

    #[test_guard::test]
    fn rectangle_with_a_zero_side_has_no_area() {
        let rect = Rect {
            width: 0.0,
            height: 5.0,
        };
        assert_close(rect.area(), 0.0);
        assert_close(rect.perimeter(), 10.0);
    }

    #[test_guard::test]
    fn rectangle_label() {
        assert_eq!(
            Rect {
                width: 1.0,
                height: 1.0
            }
            .label(),
            "rectangle"
        );
    }

    #[test_guard::test]
    fn triangle_label_is_the_default() {
        assert_eq!(
            Triangle {
                a: 3.0,
                b: 4.0,
                c: 5.0
            }
            .label(),
            "shape"
        );
    }

    #[test_guard::test]
    fn triangle_area_with_heron_formula() {
        let triangle = Triangle {
            a: 13.0,
            b: 14.0,
            c: 15.0,
        };
        assert_close(triangle.area(), 84.0);
        assert_close(triangle.perimeter(), 42.0);
    }

    #[test_guard::test]
    fn triangle_area_does_not_depend_on_the_order_of_the_sides() {
        assert_close(
            Triangle {
                a: 5.0,
                b: 3.0,
                c: 4.0,
            }
            .area(),
            6.0,
        );
        assert_close(
            Triangle {
                a: 4.0,
                b: 5.0,
                c: 3.0,
            }
            .area(),
            6.0,
        );
    }

    #[test_guard::test]
    fn equilateral_triangle_area() {
        let triangle = Triangle {
            a: 2.0,
            b: 2.0,
            c: 2.0,
        };
        assert_close(triangle.area(), 3.0_f64.sqrt());
        assert_close(triangle.perimeter(), 6.0);
    }

    #[test_guard::test]
    fn triangle_perimeter_adds_the_three_sides() {
        let triangle = Triangle {
            a: 2.0,
            b: 3.0,
            c: 4.0,
        };
        assert_close(triangle.perimeter(), 9.0);
    }

    #[test_guard::test]
    fn flat_triangle_has_no_area() {
        let triangle = Triangle {
            a: 1.0,
            b: 2.0,
            c: 3.0,
        };
        assert_close(triangle.area(), 0.0);
    }

    #[test_guard::test]
    fn summary_rounds_to_two_decimals() {
        let rect = Rect {
            width: 1.0,
            height: 1.0 / 3.0,
        };
        assert_eq!(summary(&rect), "rectangle: area 0.33, perimeter 2.67");
    }

    #[test_guard::test]
    fn summary_pads_whole_numbers_to_two_decimals() {
        let rect = Rect {
            width: 1.0,
            height: 1.0,
        };
        assert_eq!(summary(&rect), "rectangle: area 1.00, perimeter 4.00");
    }

    #[test_guard::test]
    fn summary_of_a_zero_area() {
        let rect = Rect {
            width: 0.0,
            height: 0.0,
        };
        assert_eq!(summary(&rect), "rectangle: area 0.00, perimeter 0.00");
    }

    #[test_guard::test]
    fn summary_of_an_irrational_area() {
        let triangle = Triangle {
            a: 2.0,
            b: 2.0,
            c: 2.0,
        };
        assert_eq!(summary(&triangle), "shape: area 1.73, perimeter 6.00");
    }

    #[test_guard::test]
    fn summary_of_a_user_defined_shape_with_the_default_label() {
        assert_eq!(summary(&Unit), "shape: area 1.00, perimeter 4.00");
    }

    #[test_guard::test]
    fn summary_uses_the_label_of_the_shape() {
        assert_eq!(summary(&Blob), "blob: area 2.50, perimeter 7.00");
    }
}
