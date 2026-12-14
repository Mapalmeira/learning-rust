/// Exercise 10. Returns the longest common prefix of `a` and `b`, as a slice of `a`.
///
/// Characters are compared, not bytes. The result must stay valid after `b` is gone.
pub fn common_prefix<'a>(a: &'a str, b: &str) -> &'a str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn common_prefix_of_two_words() {
        assert_eq!(common_prefix("interstellar", "internet"), "inter");
    }

    #[test]
    fn one_word_is_a_prefix_of_the_other() {
        assert_eq!((common_prefix("rust", "rustacean"), common_prefix("rustacean", "rust")), ("rust", "rust"));
    }

    #[test]
    fn no_common_prefix() {
        assert_eq!(common_prefix("abc", "xyz"), "");
    }

    #[test]
    fn prefix_with_multibyte_characters() {
        assert_eq!(common_prefix("ação", "açúcar"), "aç");
    }

    #[test]
    fn prefix_outlives_the_second_text() {
        let a = String::from("prefix-a");
        let prefix = {
            let b = String::from("prefix-b");
            common_prefix(&a, &b)
        };
        assert_eq!(prefix, "prefix-");
    }
}
