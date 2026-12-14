/// Exercise 2. Returns the first longest line of `text`, or `""` when `text` is empty.
///
/// Length is measured in bytes. Lines end with `\n` or `\r\n`; the line ending is not part of the line.
pub fn longest_line(text: &str) -> &str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn longest_line_picks_the_longest() {
        assert_eq!(longest_line("a\nabc\nab"), "abc");
    }

    #[test_guard::test]
    fn longest_line_prefers_the_first_on_a_tie() {
        assert_eq!(longest_line("ab\ncd"), "ab");
    }

    #[test_guard::test]
    fn longest_line_of_empty_text() {
        assert_eq!(longest_line(""), "");
    }

    #[test_guard::test]
    fn longest_line_is_the_last_when_it_is_the_longest() {
        assert_eq!(longest_line("a\nab\nabc"), "abc");
    }

    #[test_guard::test]
    fn longest_line_is_the_first_when_it_is_the_longest() {
        assert_eq!(longest_line("abc\nab\na"), "abc");
    }

    #[test_guard::test]
    fn longest_line_of_a_single_line() {
        assert_eq!(longest_line("only"), "only");
    }

    #[test_guard::test]
    fn longest_line_tie_keeps_the_first_slice() {
        let text = "ab\ncd\nef";
        assert_eq!(longest_line(text).as_ptr(), text.as_ptr());
    }

    #[test_guard::test]
    fn longest_line_tie_after_a_shorter_line_keeps_the_earlier_one() {
        let text = String::from("a\nbb\ncc");
        assert_eq!(
            longest_line(&text).as_ptr() as usize,
            text.as_ptr() as usize + 2
        );
    }

    #[test_guard::test]
    fn longest_line_is_a_slice_of_the_text() {
        let text = String::from("a\nlonger line\nbb");
        let result = longest_line(&text);
        assert_eq!(result.as_ptr() as usize, text.as_ptr() as usize + 2);
        assert_eq!(result.len(), 11);
    }

    #[test_guard::test]
    fn longest_line_ignores_blank_lines_around_a_line() {
        assert_eq!(longest_line("\n\nabc\n\n"), "abc");
    }

    #[test_guard::test]
    fn longest_line_of_only_newlines_is_empty() {
        assert_eq!(longest_line("\n\n"), "");
    }

    #[test_guard::test]
    fn longest_line_keeps_inner_whitespace() {
        assert_eq!(longest_line("ab\n  x  \nabc"), "  x  ");
    }

    #[test_guard::test]
    fn longest_line_measures_bytes_not_characters() {
        assert_eq!(longest_line("abc\né→"), "é→");
        assert_eq!(longest_line("cd\né"), "cd");
    }

    #[test_guard::test]
    fn longest_line_excludes_the_carriage_return() {
        assert_eq!(longest_line("ab\r\nabc\r\nb\r\n"), "abc");
    }

    #[test_guard::test]
    fn longest_line_tie_with_crlf_endings_keeps_the_first() {
        // Counting the `\r` would make the first line longer than the second.
        assert_eq!(longest_line("ab\r\ncd"), "ab");
        assert_eq!(longest_line("ab\ncd\r\n"), "ab");
        assert_eq!(longest_line("ab\r\ncd\r\n"), "ab");
    }

    #[test_guard::test]
    fn longest_line_with_crlf_is_a_slice_of_the_text() {
        let text = String::from("a\r\nbbb\r\nc");
        let line = longest_line(&text);
        assert_eq!(
            (line, line.as_ptr() as usize),
            ("bbb", text.as_ptr() as usize + 3)
        );
    }

    #[test_guard::test]
    fn longest_line_of_only_crlf_endings_is_empty() {
        assert_eq!(longest_line("\r\n\r\n"), "");
    }
}
