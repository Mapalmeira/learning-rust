/// Exercise 1. Returns the longer of the two strings, or `a` when they have the same length.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_picks_the_longer_string() {
        assert_eq!(longest("ab", "abc"), "abc");
    }

    #[test]
    fn longest_prefers_the_first_on_a_tie() {
        let (a, b) = ("ab", "cd");
        assert!(std::ptr::eq(longest(a, b), a));
    }
}
