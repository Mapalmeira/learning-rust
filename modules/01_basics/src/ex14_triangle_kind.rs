/// Exercise 14. Classifies a triangle by the lengths of its sides.
///
/// Returns `"invalid"` when a side is 0 or when one side is at least as long as the other two together.
/// Otherwise it returns `"equilateral"` (three equal sides), `"isosceles"` (exactly two) or `"scalene"` (none).
/// The sides may be as long as `u32::MAX`.
pub fn triangle_kind(a: u32, b: u32, c: u32) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn triangle_with_equal_sides() {
        assert_eq!(triangle_kind(3, 3, 3), "equilateral");
    }

    #[test_guard::test]
    fn triangle_with_two_equal_sides() {
        assert_eq!(triangle_kind(5, 3, 5), "isosceles");
    }

    #[test_guard::test]
    fn triangle_with_different_sides() {
        assert_eq!(triangle_kind(3, 4, 5), "scalene");
    }

    #[test_guard::test]
    fn triangle_with_a_zero_side() {
        assert_eq!(triangle_kind(0, 1, 1), "invalid");
    }

    #[test_guard::test]
    fn flat_triangle_is_invalid() {
        assert_eq!(triangle_kind(1, 2, 3), "invalid");
    }

    #[test_guard::test]
    fn triangle_with_huge_sides() {
        assert_eq!(triangle_kind(u32::MAX, u32::MAX, 1), "isosceles");
    }

    #[test_guard::test]
    fn triangle_isosceles_in_every_position_of_the_odd_side() {
        assert_eq!(triangle_kind(4, 4, 3), "isosceles");
        assert_eq!(triangle_kind(4, 3, 4), "isosceles");
        assert_eq!(triangle_kind(3, 4, 4), "isosceles");
    }

    #[test_guard::test]
    fn triangle_scalene_in_every_order() {
        for (a, b, c) in [
            (3, 4, 5),
            (3, 5, 4),
            (4, 3, 5),
            (4, 5, 3),
            (5, 3, 4),
            (5, 4, 3),
        ] {
            assert_eq!(triangle_kind(a, b, c), "scalene", "sides = ({a}, {b}, {c})");
        }
    }

    #[test_guard::test]
    fn triangle_scalene_just_above_the_flat_limit() {
        assert_eq!(triangle_kind(2, 3, 4), "scalene");
    }

    #[test_guard::test]
    fn triangle_flat_with_the_longest_side_in_every_position() {
        assert_eq!(triangle_kind(1, 2, 3), "invalid");
        assert_eq!(triangle_kind(3, 1, 2), "invalid");
        assert_eq!(triangle_kind(2, 3, 1), "invalid");
        assert_eq!(triangle_kind(3, 2, 1), "invalid");
    }

    #[test_guard::test]
    fn triangle_longer_than_the_other_two_together_is_invalid() {
        assert_eq!(triangle_kind(1, 2, 4), "invalid");
        assert_eq!(triangle_kind(10, 1, 1), "invalid");
    }

    #[test_guard::test]
    fn triangle_flat_with_two_equal_sides_is_invalid() {
        assert_eq!(triangle_kind(2, 2, 4), "invalid");
        assert_eq!(triangle_kind(3, 3, 6), "invalid");
    }

    #[test_guard::test]
    fn triangle_with_a_zero_side_in_every_position_is_invalid() {
        assert_eq!(triangle_kind(0, 0, 0), "invalid");
        assert_eq!(triangle_kind(0, 5, 5), "invalid");
        assert_eq!(triangle_kind(5, 0, 5), "invalid");
        assert_eq!(triangle_kind(5, 5, 0), "invalid");
    }

    #[test_guard::test]
    fn triangle_with_three_huge_equal_sides() {
        assert_eq!(triangle_kind(u32::MAX, u32::MAX, u32::MAX), "equilateral");
        assert_eq!(triangle_kind(1 << 31, 1 << 31, 1 << 31), "equilateral");
    }

    #[test_guard::test]
    fn triangle_with_huge_scalene_sides() {
        assert_eq!(
            triangle_kind(u32::MAX, u32::MAX - 1, u32::MAX - 2),
            "scalene"
        );
    }

    #[test_guard::test]
    fn triangle_with_huge_sides_on_the_flat_boundary() {
        // 2_147_483_647 + 2_147_483_648 == u32::MAX.
        assert_eq!(
            triangle_kind(2_147_483_647, 2_147_483_648, u32::MAX),
            "invalid"
        );
        assert_eq!(
            triangle_kind(2_147_483_648, u32::MAX, 2_147_483_647),
            "invalid"
        );
        assert_eq!(triangle_kind(2_147_483_648, 2_147_483_648, 1), "isosceles");
    }

    #[test_guard::test]
    fn triangle_with_one_tiny_side_and_two_huge_ones() {
        assert_eq!(triangle_kind(1, u32::MAX, u32::MAX), "isosceles");
        assert_eq!(triangle_kind(u32::MAX, 1, 1), "invalid");
    }
}
