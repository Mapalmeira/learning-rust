/// Exercise 2. Returns the first longest line of `text`, or `""` when `text` is empty.
pub fn longest_line(text: &str) -> &str {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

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
}
