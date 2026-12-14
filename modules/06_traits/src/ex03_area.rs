/// A shape with an area.
pub trait Area {
    fn area(&self) -> f64;
}

pub struct Square {
    pub side: f64,
}

pub struct Circle {
    pub radius: f64,
}

/// Exercise 3a. The area of a square is `side * side`.
impl Area for Square {
    fn area(&self) -> f64 {
        todo!()
    }
}

/// Exercise 3b. The area of a circle is `PI * radius * radius`.
impl Area for Circle {
    fn area(&self) -> f64 {
        todo!()
    }
}

/// Exercise 3c. Adds up the areas of shapes of different types.
pub fn total_area(shapes: &[Box<dyn Area>]) -> f64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    struct Fixed(f64);

    impl Area for Fixed {
        fn area(&self) -> f64 {
            self.0
        }
    }

    fn assert_close(actual: f64, expected: f64) {
        assert!(
            (actual - expected).abs() < 1e-9,
            "expected {expected}, got {actual}"
        );
    }

    #[test_guard::test]
    fn square_area() {
        assert_close(Square { side: 3.0 }.area(), 9.0);
    }

    #[test_guard::test]
    fn circle_area() {
        assert_close(Circle { radius: 1.0 }.area(), std::f64::consts::PI);
    }

    #[test_guard::test]
    fn total_area_of_mixed_shapes() {
        let shapes: Vec<Box<dyn Area>> = vec![
            Box::new(Square { side: 2.0 }),
            Box::new(Circle { radius: 1.0 }),
        ];
        assert_close(total_area(&shapes), 4.0 + std::f64::consts::PI);
    }

    #[test_guard::test]
    fn total_area_of_no_shapes() {
        assert_eq!(total_area(&[]), 0.0);
    }

    #[test_guard::test]
    fn square_area_with_a_fractional_side() {
        assert_close(Square { side: 2.5 }.area(), 6.25);
    }

    #[test_guard::test]
    fn square_area_is_zero_for_a_zero_side() {
        assert_eq!(Square { side: 0.0 }.area(), 0.0);
    }

    #[test_guard::test]
    fn circle_area_is_quadratic_in_the_radius() {
        assert_close(Circle { radius: 3.0 }.area(), 9.0 * std::f64::consts::PI);
        assert_close(Circle { radius: 0.5 }.area(), 0.25 * std::f64::consts::PI);
    }

    #[test_guard::test]
    fn circle_area_is_zero_for_a_zero_radius() {
        assert_eq!(Circle { radius: 0.0 }.area(), 0.0);
    }

    #[test_guard::test]
    fn total_area_of_a_single_shape() {
        let shapes: Vec<Box<dyn Area>> = vec![Box::new(Square { side: 5.0 })];
        assert_close(total_area(&shapes), 25.0);
    }

    #[test_guard::test]
    fn total_area_counts_the_first_and_the_last_shape() {
        let shapes: Vec<Box<dyn Area>> = vec![
            Box::new(Fixed(1.0)),
            Box::new(Fixed(10.0)),
            Box::new(Fixed(100.0)),
        ];
        assert_eq!(total_area(&shapes), 111.0);
    }

    #[test_guard::test]
    fn total_area_counts_repeated_shapes_each_time() {
        let shapes: Vec<Box<dyn Area>> = vec![
            Box::new(Square { side: 2.0 }),
            Box::new(Square { side: 2.0 }),
            Box::new(Square { side: 2.0 }),
        ];
        assert_close(total_area(&shapes), 12.0);
    }

    #[test_guard::test]
    fn total_area_of_a_user_defined_shape() {
        let shapes: Vec<Box<dyn Area>> = vec![Box::new(Fixed(0.5)), Box::new(Square { side: 1.0 })];
        assert_close(total_area(&shapes), 1.5);
    }
}
