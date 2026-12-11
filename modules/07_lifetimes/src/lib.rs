//! Module 7: lifetimes.
//!
//! Replace each `todo!()` with a working implementation.
//! Run the tests of this module with `cargo test -p lifetimes`.

// Delete the next line once the exercises are solved, so the compiler can report unused code again.
#![allow(unused_variables, unused_imports, dead_code)]

/// Exercise 1. Returns the longer of the two strings, or `a` when they have the same length.
///
/// The result is one of the two inputs, so both inputs carry the same lifetime `'a`:
/// the result is valid only while both of them are.
pub fn longest<'a>(a: &'a str, b: &'a str) -> &'a str {
    todo!()
}

/// Exercise 2. Returns the first longest line of `text`, or `""` when `text` is empty.
///
/// There is one input reference, so the compiler needs no annotation: the result borrows from `text`.
pub fn longest_line(text: &str) -> &str {
    todo!()
}

/// Splits a text into whitespace-separated tokens, one at a time, without copying.
///
/// The parser stores a slice of the text, so the struct needs a lifetime parameter `'a`.
pub struct Parser<'a> {
    remaining: &'a str,
}

impl<'a> Parser<'a> {
    /// Creates a parser over `input`.
    pub fn new(input: &'a str) -> Self {
        todo!()
    }

    /// Returns the next token and moves past it, or `None` when only whitespace is left.
    ///
    /// The token is a slice of the original text, not of the parser.
    /// That is why the return type is `Option<&'a str>` and not `Option<&str>`:
    /// the token stays valid after the parser is gone.
    pub fn next_token(&mut self) -> Option<&'a str> {
        todo!()
    }
}

/// Exercise 4. Returns the words of `text` that start with `prefix`, in order.
///
/// The words are slices of `text`, so the result is tied to `text`'s lifetime `'a`.
/// The `prefix` is only used during the call and needs no lifetime in the result.
pub fn words_starting_with<'a>(text: &'a str, prefix: &str) -> Vec<&'a str> {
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

    #[test]
    fn longest_line_picks_the_longest() {
        assert_eq!(longest_line("a\nabc\nab"), "abc");
    }

    #[test]
    fn longest_line_prefers_the_first_on_a_tie() {
        assert_eq!(longest_line("ab\ncd"), "ab");
    }

    #[test]
    fn longest_line_of_empty_text() {
        assert_eq!(longest_line(""), "");
    }

    #[test]
    fn parser_yields_tokens_in_order() {
        let mut parser = Parser::new("  let x  =  5 ");
        let tokens: Vec<_> = std::iter::from_fn(|| parser.next_token()).collect();
        assert_eq!(tokens, vec!["let", "x", "=", "5"]);
    }

    #[test]
    fn parser_of_blank_text_yields_nothing() {
        assert_eq!(Parser::new("   ").next_token(), None);
    }

    #[test]
    fn parser_keeps_returning_none_at_the_end() {
        let mut parser = Parser::new("a");
        parser.next_token();
        assert_eq!((parser.next_token(), parser.next_token()), (None, None));
    }

    #[test]
    fn token_outlives_the_parser() {
        let text = String::from("first second");
        let token;
        {
            let mut parser = Parser::new(&text);
            token = parser.next_token();
        }
        assert_eq!(token, Some("first"));
    }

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
