/// Exercise 1. Returns the longer of the two strings, or `a` when they have the same length.
///
/// Length is measured in bytes.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn longest_picks_the_longer_string() {
        assert_eq!(longest("ab", "abc"), "abc");
    }

    #[test_guard::test]
    fn longest_prefers_the_first_on_a_tie() {
        let (a, b) = ("ab", "cd");
        assert!(std::ptr::eq(longest(a, b), a));
    }

    #[test_guard::test]
    fn longest_picks_the_second_when_it_is_longer() {
        let (a, b) = ("ab", "abc");
        assert!(std::ptr::eq(longest(a, b), b));
    }

    #[test_guard::test]
    fn longest_picks_the_first_when_it_is_longer() {
        let (a, b) = ("abc", "ab");
        assert!(std::ptr::eq(longest(a, b), a));
    }

    #[test_guard::test]
    fn longest_of_two_empty_strings_is_the_first() {
        let (a, b) = ("", "");
        assert!(std::ptr::eq(longest(a, b), a));
    }

    #[test_guard::test]
    fn longest_with_one_empty_string() {
        assert_eq!((longest("", "x"), longest("x", "")), ("x", "x"));
    }

    #[test_guard::test]
    fn longest_ties_by_bytes_not_by_characters() {
        // "é" has one character but two bytes, like "cd".
        let (a, b) = ("cd", "é");
        assert!(std::ptr::eq(longest(a, b), a));
        let (a, b) = ("é", "cd");
        assert!(std::ptr::eq(longest(a, b), a));
    }

    #[test_guard::test]
    fn longest_compares_multibyte_text_by_bytes() {
        assert_eq!(longest("ab", "é→"), "é→");
        assert_eq!(longest("é→", "ab"), "é→");
        assert_eq!(longest("é", "a"), "é");
    }
}
