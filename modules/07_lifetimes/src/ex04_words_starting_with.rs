/// Exercise 4. Returns the words of `text` that start with `prefix`, in order.
///
/// The words must stay valid after `prefix` is gone.
pub fn words_starting_with<'a>(text: &'a str, prefix: &str) -> Vec<&'a str> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn words_are_selected_by_prefix() {
        assert_eq!(
            words_starting_with("apple banana avocado", "a"),
            vec!["apple", "avocado"]
        );
    }

    #[test]
    fn words_outlive_the_prefix() {
        let text = "apple banana avocado";
        let words = {
            let prefix = String::from("b");
            words_starting_with(text, &prefix)
        };
        assert_eq!(words, vec!["banana"]);
    }

    #[test]
    fn no_word_matches_the_prefix() {
        assert!(words_starting_with("apple", "z").is_empty());
    }
}
