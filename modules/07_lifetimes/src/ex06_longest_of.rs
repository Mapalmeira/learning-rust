/// Exercise 6. Returns the longest of `words` (the first one on a tie), or `None` when there are none.
///
/// The slice and the strings in it have different lifetimes: `&[&'a str]`. The result is one of the strings,
/// so it carries `'a`, the strings' lifetime, and stays valid after the slice itself is gone.
pub fn longest_of<'a>(words: &[&'a str]) -> Option<&'a str> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn longest_of_several_words() {
        assert_eq!(longest_of(&["a", "abc", "ab"]), Some("abc"));
    }

    #[test]
    fn longest_of_prefers_the_first_on_a_tie() {
        let words = ["ab", "cd"];
        assert!(std::ptr::eq(longest_of(&words).unwrap(), words[0]));
    }

    #[test]
    fn longest_of_nothing() {
        assert_eq!(longest_of(&[]), None);
    }

    #[test]
    fn result_outlives_the_slice() {
        let text = String::from("short longest mid");
        let result = {
            let words: Vec<&str> = text.split(' ').collect();
            longest_of(&words)
        };
        assert_eq!(result, Some("longest"));
    }
}
