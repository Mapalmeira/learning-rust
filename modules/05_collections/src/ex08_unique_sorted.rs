use std::collections::BTreeSet;

/// Exercise 8. Returns the distinct numbers of `numbers` in ascending order.
///
/// A `BTreeSet` stores each value once and iterates in order: `collect` into it, then into a `Vec`.
/// Afterwards, try the alternative without a set: `to_vec`, `sort` and `dedup`.
pub fn unique_sorted(numbers: &[i32]) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn duplicates_are_removed_and_sorted() {
        assert_eq!(unique_sorted(&[3, 1, 3, 2, 1]), vec![1, 2, 3]);
    }

    #[test]
    fn unique_of_empty_slice() {
        assert_eq!(unique_sorted(&[]), Vec::<i32>::new());
    }
}
