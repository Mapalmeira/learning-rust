/// Exercise 1. Counts the vowels `a e i o u` in `text`, in either case.
///
/// The function only reads `text`, so it borrows it with `&str`.
/// `text.chars()` yields the characters one by one.
pub fn count_vowels(text: &str) -> usize {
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
}
