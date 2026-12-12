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
/// `f64::sqrt` computes the square root.
impl Shape for Triangle {
    fn area(&self) -> f64 {
        todo!()
    }

    fn perimeter(&self) -> f64 {
        todo!()
    }
}

/// Exercise 9c. Describes any shape as `<label>: area <area>, perimeter <perimeter>`, with two decimals.
///
/// A generic function with a trait bound: the compiler writes one copy per shape type (static dispatch),
/// unlike `Box<dyn Area>` in exercise 3. `{:.2}` prints a float with two decimals.
pub fn summary<S: Shape>(shape: &S) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rectangle_summary() {
        let rect = Rect { width: 2.0, height: 3.0 };
        assert_eq!(summary(&rect), "rectangle: area 6.00, perimeter 10.00");
    }

    #[test]
    fn triangle_uses_the_default_label() {
        let triangle = Triangle { a: 3.0, b: 4.0, c: 5.0 };
        assert_eq!(summary(&triangle), "shape: area 6.00, perimeter 12.00");
    }
}
