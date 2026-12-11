//! Module 2: ownership, borrowing and slices.
//!
//! Replace each `todo!()` with a working implementation.
//! Run the tests of this module with `cargo test -p ownership`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

/// Exercise 1. Counts the vowels `a e i o u` in `text`, in either case.
///
/// The function only reads `text`, so it borrows it with `&str`.
/// `text.chars()` yields the characters one by one.
pub fn count_vowels(text: &str) -> usize {
    todo!()
}

/// Exercise 2. Returns the part of `text` before the first space, or all of `text` when it has no space.
///
/// The result is a slice of `text`, not a new `String`: no memory is copied.
/// The compiler infers that the returned reference lives as long as `text` (module 7 explains how).
pub fn first_word(text: &str) -> &str {
    todo!()
}

/// Exercise 3. Appends `!` to the end of `text`, changing the caller's string.
///
/// A `&mut String` lets the function modify the string without taking ownership.
pub fn append_exclamation(text: &mut String) {
    todo!()
}

/// Exercise 4. Takes ownership of `text` and returns it in upper case.
///
/// After the call the caller can no longer use the string it passed in: it was moved.
pub fn shout(text: String) -> String {
    todo!()
}

/// Exercise 5. Doubles every number in `numbers`, in place.
///
/// A `&mut [i32]` is a mutable slice: it works for arrays and for vectors alike.
pub fn double_in_place(numbers: &mut [i32]) {
    todo!()
}

/// Exercise 6. Swaps the first and the last element of `numbers`.
///
/// Slices with fewer than two elements stay unchanged.
pub fn swap_ends(numbers: &mut [i32]) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn vowels_are_counted_in_both_cases() {
        assert_eq!(count_vowels("Rust Is Awesome"), 6);
    }

    #[test]
    fn vowels_of_empty_text() {
        assert_eq!(count_vowels(""), 0);
    }

    #[test]
    fn vowels_ignore_consonants() {
        assert_eq!(count_vowels("rhythm"), 0);
    }

    #[test]
    fn first_word_stops_at_the_first_space() {
        assert_eq!(first_word("hello brave world"), "hello");
    }

    #[test]
    fn first_word_of_a_single_word() {
        assert_eq!(first_word("hello"), "hello");
    }

    #[test]
    fn first_word_of_empty_text() {
        assert_eq!(first_word(""), "");
    }

    #[test]
    fn exclamation_changes_the_callers_string() {
        let mut text = String::from("hi");
        append_exclamation(&mut text);
        assert_eq!(text, "hi!");
    }

    #[test]
    fn shout_returns_upper_case() {
        assert_eq!(shout(String::from("hi there")), "HI THERE");
    }

    #[test]
    fn doubling_changes_an_array() {
        let mut numbers = [1, 2, 3];
        double_in_place(&mut numbers);
        assert_eq!(numbers, [2, 4, 6]);
    }

    #[test]
    fn doubling_changes_only_the_slice() {
        let mut numbers = vec![1, 2, 3, 4];
        double_in_place(&mut numbers[1..3]);
        assert_eq!(numbers, vec![1, 4, 6, 4]);
    }

    #[test]
    fn swap_ends_of_three_numbers() {
        let mut numbers = [1, 2, 3];
        swap_ends(&mut numbers);
        assert_eq!(numbers, [3, 2, 1]);
    }

    #[test]
    fn swap_ends_of_one_number_does_nothing() {
        let mut numbers = [7];
        swap_ends(&mut numbers);
        assert_eq!(numbers, [7]);
    }

    #[test]
    fn swap_ends_of_empty_slice_does_nothing() {
        let mut numbers: [i32; 0] = [];
        swap_ends(&mut numbers);
        assert_eq!(numbers, []);
    }
}
