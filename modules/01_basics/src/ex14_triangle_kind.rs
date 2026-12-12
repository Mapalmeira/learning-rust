/// Exercise 14. Classifies a triangle by the lengths of its sides.
///
/// Returns `"invalid"` when a side is 0 or when one side is at least as long as the other two together.
/// Otherwise it returns `"equilateral"` (three equal sides), `"isosceles"` (exactly two) or `"scalene"` (none).
/// Review of exercise 4: `a + b` overflows a `u32` for long sides, so add in a `u64`.
pub fn triangle_kind(a: u32, b: u32, c: u32) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn triangle_with_equal_sides() {
        assert_eq!(triangle_kind(3, 3, 3), "equilateral");
    }

    #[test]
    fn triangle_with_two_equal_sides() {
        assert_eq!(triangle_kind(5, 3, 5), "isosceles");
    }

    #[test]
    fn triangle_with_different_sides() {
        assert_eq!(triangle_kind(3, 4, 5), "scalene");
    }

    #[test]
    fn triangle_with_a_zero_side() {
        assert_eq!(triangle_kind(0, 1, 1), "invalid");
    }

    #[test]
    fn flat_triangle_is_invalid() {
        assert_eq!(triangle_kind(1, 2, 3), "invalid");
    }

    #[test]
    fn triangle_with_huge_sides() {
        assert_eq!(triangle_kind(u32::MAX, u32::MAX, 1), "isosceles");
    }
}
