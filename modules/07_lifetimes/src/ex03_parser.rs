/// Splits a text into whitespace-separated tokens, one at a time, without copying.
/// Whitespace means any Unicode whitespace character, such as a tab, a newline or U+00A0.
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
    /// A token must stay valid after the parser is gone.
    pub fn next_token(&mut self) -> Option<&'a str> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn parser_yields_tokens_in_order() {
        let mut parser = Parser::new("  let x  =  5 ");
        let tokens: Vec<_> = std::iter::from_fn(|| parser.next_token())
            .take(100)
            .collect();
        assert_eq!(tokens, vec!["let", "x", "=", "5"]);
    }

    #[test_guard::test]
    fn parser_of_blank_text_yields_nothing() {
        assert_eq!(Parser::new("   ").next_token(), None);
    }

    #[test_guard::test]
    fn parser_keeps_returning_none_at_the_end() {
        let mut parser = Parser::new("a");
        parser.next_token();
        assert_eq!((parser.next_token(), parser.next_token()), (None, None));
    }

    #[test_guard::test]
    fn token_outlives_the_parser() {
        let text = String::from("first second");
        let token;
        {
            let mut parser = Parser::new(&text);
            token = parser.next_token();
        }
        assert_eq!(token, Some("first"));
    }

    #[test_guard::test]
    fn parser_of_empty_text_yields_nothing() {
        assert_eq!(Parser::new("").next_token(), None);
    }

    #[test_guard::test]
    fn parser_yields_a_single_token() {
        let mut parser = Parser::new("solo");
        assert_eq!(
            (parser.next_token(), parser.next_token()),
            (Some("solo"), None)
        );
    }

    #[test_guard::test]
    fn parser_splits_on_tabs_and_newlines() {
        let mut parser = Parser::new("a\tb\nc\r\nd");
        let tokens: Vec<_> = std::iter::from_fn(|| parser.next_token())
            .take(100)
            .collect();
        assert_eq!(tokens, vec!["a", "b", "c", "d"]);
    }

    #[test_guard::test]
    fn parser_treats_repeated_whitespace_as_one_separator() {
        let mut parser = Parser::new("a \t\n  b");
        let tokens: Vec<_> = std::iter::from_fn(|| parser.next_token())
            .take(100)
            .collect();
        assert_eq!(tokens, vec!["a", "b"]);
    }

    #[test_guard::test]
    fn parser_ignores_trailing_whitespace() {
        let mut parser = Parser::new("a   ");
        assert_eq!(
            (parser.next_token(), parser.next_token()),
            (Some("a"), None)
        );
    }

    #[test_guard::test]
    fn parser_yields_multibyte_tokens_whole() {
        let mut parser = Parser::new("é → 🦀x naïve");
        let tokens: Vec<_> = std::iter::from_fn(|| parser.next_token())
            .take(100)
            .collect();
        assert_eq!(tokens, vec!["é", "→", "🦀x", "naïve"]);
    }

    #[test_guard::test]
    fn parser_tokens_are_slices_of_the_input() {
        let text = String::from("  ab cd");
        let mut parser = Parser::new(&text);
        let first = parser.next_token().unwrap();
        let second = parser.next_token().unwrap();
        let base = text.as_ptr() as usize;
        assert_eq!(first.as_ptr() as usize, base + 2);
        assert_eq!(second.as_ptr() as usize, base + 5);
    }

    #[test_guard::test]
    fn all_tokens_outlive_the_parser() {
        let text = String::from("one two three");
        let tokens: Vec<&str>;
        {
            let mut parser = Parser::new(&text);
            tokens = std::iter::from_fn(|| parser.next_token())
                .take(100)
                .collect();
        }
        assert_eq!(tokens, vec!["one", "two", "three"]);
    }

    #[test_guard::test]
    fn parser_splits_on_non_breaking_and_other_unicode_spaces() {
        let mut parser = Parser::new("a\u{a0}b\u{2003}c\u{3000}d");
        let tokens: Vec<_> = std::iter::from_fn(|| parser.next_token())
            .take(100)
            .collect();
        assert_eq!(tokens, vec!["a", "b", "c", "d"]);
    }

    #[test_guard::test]
    fn parser_skips_leading_and_trailing_unicode_whitespace() {
        let mut parser = Parser::new("\u{a0}\u{a0}x\u{a0}");
        assert_eq!(
            (parser.next_token(), parser.next_token()),
            (Some("x"), None)
        );
    }

    #[test_guard::test]
    fn parser_of_only_unicode_whitespace_yields_nothing() {
        assert_eq!(Parser::new("\u{a0}\t\u{2003}\n").next_token(), None);
    }
}
