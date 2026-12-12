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
///
/// `Box<dyn Area>` is a trait object: the concrete type is looked up at run time, like a Java interface.
pub fn total_area(shapes: &[Box<dyn Area>]) -> f64 {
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
    fn square_area() {
        assert_close(Square { side: 3.0 }.area(), 9.0);
    }

    #[test]
    fn circle_area() {
        assert_close(Circle { radius: 1.0 }.area(), std::f64::consts::PI);
    }

    #[test]
    fn total_area_of_mixed_shapes() {
        let shapes: Vec<Box<dyn Area>> = vec![
            Box::new(Square { side: 2.0 }),
            Box::new(Circle { radius: 1.0 }),
        ];
        assert_close(total_area(&shapes), 4.0 + std::f64::consts::PI);
    }

    #[test]
    fn total_area_of_no_shapes() {
        assert_close(total_area(&[]), 0.0);
    }
}
