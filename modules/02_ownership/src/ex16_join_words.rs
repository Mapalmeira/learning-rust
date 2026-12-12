/// Exercise 16. Joins `words` into one `String`, putting `separator` between neighbours.
///
/// `join_words(&["a", "b", "c"], "-")` is `"a-b-c"`; no word gives `""`.
/// Review: the words are borrowed (`&[&str]`) and the result is a new owned `String`.
/// Write it with `push_str` first; afterwards, compare with the slice method `join`.
pub fn join_words(words: &[&str], separator: &str) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn join_with_a_dash() {
        assert_eq!(join_words(&["a", "b", "c"], "-"), "a-b-c");
    }

    #[test]
    fn join_with_a_longer_separator() {
        assert_eq!(join_words(&["x", "y"], ", "), "x, y");
    }

    #[test]
    fn join_of_one_word() {
        assert_eq!(join_words(&["solo"], "-"), "solo");
    }

    #[test]
    fn join_of_no_words() {
        assert_eq!(join_words(&[], "-"), "");
    }
}
