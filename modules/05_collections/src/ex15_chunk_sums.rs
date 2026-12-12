/// Exercise 15. Splits `numbers` into consecutive groups of `size` and returns the sum of each group.
///
/// The last group may be shorter. `chunk_sums(&[1, 2, 3, 4, 5], 2)` is `[3, 7, 5]`.
/// `slice.chunks(size)` yields the groups as slices; it panics when `size` is 0.
///
/// # Panics
/// Panics when `size` is 0, with a message that contains `size` (the panic of `chunks` already does).
pub fn chunk_sums(numbers: &[i32], size: usize) -> Vec<i32> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn chunks_with_a_shorter_last_group() {
        assert_eq!(chunk_sums(&[1, 2, 3, 4, 5], 2), vec![3, 7, 5]);
    }

    #[test]
    fn one_chunk_holds_everything() {
        assert_eq!(chunk_sums(&[1, 2, 3], 10), vec![6]);
    }

    #[test]
    fn chunks_of_nothing() {
        assert_eq!(chunk_sums(&[], 3), Vec::<i32>::new());
    }

    #[test]
    #[should_panic(expected = "size")]
    fn chunk_size_zero_panics() {
        chunk_sums(&[1], 0);
    }
}
