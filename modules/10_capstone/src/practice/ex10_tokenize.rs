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
/// counted in characters from 0.
pub fn tokenize(text: &str) -> Result<Vec<Token>, String> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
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

    #[test_guard::test]
    fn division_and_no_spaces() {
        assert_eq!(
            tokenize("8/2"),
            Ok(vec![Token::Number(8), Token::Slash, Token::Number(2)])
        );
    }

    #[test_guard::test]
    fn blank_text_has_no_tokens() {
        assert_eq!(tokenize("   "), Ok(vec![]));
    }

    #[test_guard::test]
    fn unexpected_character_reports_its_position() {
        assert_eq!(
            tokenize("1 + é"),
            Err("unexpected character 'é' at 4".to_string())
        );
    }

    use Token::*;

    #[test_guard::test]
    fn empty_text_has_no_tokens() {
        assert_eq!(tokenize(""), Ok(vec![]));
    }

    #[test_guard::test]
    fn a_single_number() {
        assert_eq!(tokenize("7"), Ok(vec![Number(7)]));
    }

    #[test_guard::test]
    fn digits_form_one_number() {
        assert_eq!(tokenize("12345"), Ok(vec![Number(12345)]));
    }

    #[test_guard::test]
    fn leading_zeros_are_part_of_the_number() {
        assert_eq!(tokenize("007"), Ok(vec![Number(7)]));
    }

    #[test_guard::test]
    fn numbers_may_use_the_whole_i64_range_of_positive_values() {
        assert_eq!(tokenize("9223372036854775807"), Ok(vec![Number(i64::MAX)]));
    }

    #[test_guard::test]
    fn spaces_separate_numbers() {
        assert_eq!(
            tokenize("1 2  3"),
            Ok(vec![Number(1), Number(2), Number(3)])
        );
    }

    #[test_guard::test]
    fn numbers_and_operators_need_no_spaces() {
        assert_eq!(tokenize("12+34"), Ok(vec![Number(12), Plus, Number(34)]));
    }

    #[test_guard::test]
    fn every_operator_and_parenthesis_has_its_token() {
        assert_eq!(
            tokenize("+-*/()"),
            Ok(vec![Plus, Minus, Star, Slash, LeftParen, RightParen])
        );
    }

    #[test_guard::test]
    fn a_minus_sign_is_a_separate_token() {
        assert_eq!(tokenize("-3"), Ok(vec![Minus, Number(3)]));
        assert_eq!(
            tokenize("1 - -2"),
            Ok(vec![Number(1), Minus, Minus, Number(2)])
        );
    }

    #[test_guard::test]
    fn adjacent_operators_stay_separate() {
        assert_eq!(tokenize("1++2"), Ok(vec![Number(1), Plus, Plus, Number(2)]));
        assert_eq!(tokenize("*/"), Ok(vec![Star, Slash]));
    }

    #[test_guard::test]
    fn nested_parentheses() {
        assert_eq!(
            tokenize("((1))"),
            Ok(vec![
                LeftParen,
                LeftParen,
                Number(1),
                RightParen,
                RightParen
            ])
        );
    }

    #[test_guard::test]
    fn unbalanced_parentheses_are_still_tokens() {
        assert_eq!(tokenize(")("), Ok(vec![RightParen, LeftParen]));
    }

    #[test_guard::test]
    fn an_unexpected_character_at_the_start() {
        assert_eq!(
            tokenize("x + 1"),
            Err("unexpected character 'x' at 0".to_string())
        );
    }

    #[test_guard::test]
    fn trailing_garbage_is_reported_after_the_valid_part() {
        assert_eq!(
            tokenize("1 + 2 x"),
            Err("unexpected character 'x' at 6".to_string())
        );
    }

    #[test_guard::test]
    fn the_position_counts_characters_after_long_numbers() {
        assert_eq!(
            tokenize("12 + 345 $"),
            Err("unexpected character '$' at 9".to_string())
        );
    }

    #[test_guard::test]
    fn the_first_bad_character_is_the_one_reported() {
        assert_eq!(
            tokenize("1 a b"),
            Err("unexpected character 'a' at 2".to_string())
        );
    }

    #[test_guard::test]
    fn multibyte_characters_are_reported_whole() {
        assert_eq!(
            tokenize("1+€"),
            Err("unexpected character '€' at 2".to_string())
        );
        assert_eq!(
            tokenize("😀"),
            Err("unexpected character '😀' at 0".to_string())
        );
    }

    #[test_guard::test]
    fn a_decimal_point_is_unexpected() {
        assert_eq!(
            tokenize("1.5"),
            Err("unexpected character '.' at 1".to_string())
        );
    }

    #[test_guard::test]
    fn a_letter_right_after_a_number_is_unexpected() {
        assert_eq!(
            tokenize("12a"),
            Err("unexpected character 'a' at 2".to_string())
        );
    }
}
