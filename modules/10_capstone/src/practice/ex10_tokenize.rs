/// A piece of an arithmetic expression.
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum Token {
    Number(i64),
    Plus,
    Minus,
    Star,
    Slash,
    LeftParen,
    RightParen,
}

/// Exercise 10. Splits an expression such as `"12 + 3*(4 - 1)"` into tokens.
///
/// Spaces separate nothing by themselves and are skipped. Consecutive digits form one number.
/// Any other character gives `Err("unexpected character '<c>' at <i>")`, where `<i>` is its position
/// counted in characters from 0. Review of modules 3 and 4: an enum per token kind and a `Result`.
/// `chars().peekable()` lets you look at the next character without consuming it.
pub fn tokenize(text: &str) -> Result<Vec<Token>, String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn expression_is_tokenized() {
        use Token::*;
        assert_eq!(
            tokenize("12 + 3*(4 - 1)"),
            Ok(vec![
                Number(12),
                Plus,
                Number(3),
                Star,
                LeftParen,
                Number(4),
                Minus,
                Number(1),
                RightParen
            ])
        );
    }

    #[test]
    fn division_and_no_spaces() {
        assert_eq!(
            tokenize("8/2"),
            Ok(vec![Token::Number(8), Token::Slash, Token::Number(2)])
        );
    }

    #[test]
    fn blank_text_has_no_tokens() {
        assert_eq!(tokenize("   "), Ok(vec![]));
    }

    #[test]
    fn unexpected_character_reports_its_position() {
        assert_eq!(tokenize("1 + é"), Err("unexpected character 'é' at 4".to_string()));
    }
}
