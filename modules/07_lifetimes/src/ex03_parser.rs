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

#[cfg(test)]
mod tests {
    use super::*;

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
}
