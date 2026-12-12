/// Exercise 11. Adds up the numbers in `numbers`. An empty slice sums to 0.
///
/// Review of exercise 5: `&[i32]` is a read-only slice and accepts arrays, vectors and parts of them.
/// Write a `for` loop over the slice; iterating a `&[i32]` yields `&i32`, which you dereference with `*`.
pub fn sum_slice(numbers: &[i32]) -> i32 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn sum_of_an_array() {
        assert_eq!(sum_slice(&[1, 2, 3]), 6);
    }

    #[test]
    fn sum_of_part_of_a_vector() {
        let numbers = vec![10, 20, 30, 40];
        assert_eq!(sum_slice(&numbers[1..3]), 50);
    }

    #[test]
    fn sum_of_empty_slice() {
        assert_eq!(sum_slice(&[]), 0);
    }

    #[test]
    fn caller_keeps_its_vector() {
        let numbers = vec![1, 1];
        let total = sum_slice(&numbers);
        assert_eq!((total, numbers.len()), (2, 2));
    }
}
