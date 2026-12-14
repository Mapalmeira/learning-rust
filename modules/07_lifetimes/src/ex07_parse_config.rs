/// One `key = value` setting. Both fields borrow from the configuration text.
#[derive(Debug, PartialEq)]
pub struct Setting<'a> {
    pub key: &'a str,
    pub value: &'a str,
}

/// Exercise 7. Parses a configuration text with one `key = value` setting per line.
///
/// Lines end with `\n` or `\r\n`; the line ending is not part of the line.
/// Each line is split at its first `=`. Keys and values are trimmed.
/// Blank lines, comments and lines without `=` are skipped.
/// A line is a comment when its first non-whitespace character is `#`. A line whose key is empty after trimming is skipped.
/// No string is copied: the settings borrow from `text`.
pub fn parse_config<'a>(text: &'a str) -> Vec<Setting<'a>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn settings_are_parsed_in_order() {
        let text = "name = demo\n# a comment\n\nport=8080\nnot a setting";
        assert_eq!(
            parse_config(text),
            vec![
                Setting {
                    key: "name",
                    value: "demo"
                },
                Setting {
                    key: "port",
                    value: "8080"
                }
            ]
        );
    }

    #[test_guard::test]
    fn settings_point_into_the_text() {
        let text = String::from("a=b");
        let settings = parse_config(&text);
        assert!(std::ptr::eq(settings[0].key, &text[0..1]));
    }

    #[test_guard::test]
    fn empty_text_has_no_settings() {
        assert!(parse_config("").is_empty());
    }

    fn pairs<'a>(settings: &[Setting<'a>]) -> Vec<(&'a str, &'a str)> {
        settings.iter().map(|s| (s.key, s.value)).collect()
    }

    #[test_guard::test]
    fn spaces_around_keys_and_values_are_trimmed() {
        assert_eq!(pairs(&parse_config("   k   =   v   ")), vec![("k", "v")]);
    }

    #[test_guard::test]
    fn tabs_around_keys_and_values_are_trimmed() {
        assert_eq!(pairs(&parse_config("\tk\t=\tv\t")), vec![("k", "v")]);
    }

    #[test_guard::test]
    fn values_keep_inner_spaces() {
        assert_eq!(
            pairs(&parse_config("title = hello big world")),
            vec![("title", "hello big world")]
        );
    }

    #[test_guard::test]
    fn only_the_first_equals_sign_separates() {
        assert_eq!(
            pairs(&parse_config("expr = a = b")),
            vec![("expr", "a = b")]
        );
        assert_eq!(pairs(&parse_config("a==b")), vec![("a", "=b")]);
    }

    #[test_guard::test]
    fn empty_value_is_kept() {
        assert_eq!(
            pairs(&parse_config("key =\nother=   ")),
            vec![("key", ""), ("other", "")]
        );
    }

    #[test_guard::test]
    fn comment_lines_are_skipped_even_when_they_contain_equals() {
        assert!(parse_config("# a = b\n#c=d").is_empty());
    }

    #[test_guard::test]
    fn hash_inside_a_value_is_kept() {
        assert_eq!(
            pairs(&parse_config("color = #fff")),
            vec![("color", "#fff")]
        );
    }

    #[test_guard::test]
    fn whitespace_only_lines_are_skipped() {
        assert!(parse_config("   \n\t\n \t ").is_empty());
    }

    #[test_guard::test]
    fn lines_without_equals_are_skipped_between_settings() {
        assert_eq!(
            pairs(&parse_config("a=1\njunk\nb=2\nmore junk\nc=3")),
            vec![("a", "1"), ("b", "2"), ("c", "3")]
        );
    }

    #[test_guard::test]
    fn duplicate_keys_are_all_kept_in_order() {
        assert_eq!(
            pairs(&parse_config("k=1\nk=2")),
            vec![("k", "1"), ("k", "2")]
        );
    }

    #[test_guard::test]
    fn last_line_with_and_without_a_trailing_newline() {
        assert_eq!(
            pairs(&parse_config("a=1\nb=2")),
            vec![("a", "1"), ("b", "2")]
        );
        assert_eq!(
            pairs(&parse_config("a=1\nb=2\n")),
            vec![("a", "1"), ("b", "2")]
        );
    }

    #[test_guard::test]
    fn multibyte_keys_and_values() {
        assert_eq!(
            pairs(&parse_config("clé = välue→✓\n🦀=é")),
            vec![("clé", "välue→✓"), ("🦀", "é")]
        );
    }

    #[test_guard::test]
    fn keys_and_values_are_slices_of_the_text() {
        let text = String::from("  key = value  \nb = c");
        let settings = parse_config(&text);
        let base = text.as_ptr() as usize;
        assert_eq!(settings[0].key.as_ptr() as usize, base + 2);
        assert_eq!(settings[0].value.as_ptr() as usize, base + 8);
        assert_eq!(settings[1].value.as_ptr() as usize, base + text.len() - 1);
    }

    #[test_guard::test]
    fn crlf_line_endings_are_not_part_of_the_value() {
        assert_eq!(
            pairs(&parse_config("a=1\r\nb = 2\r\n\r\n# c\r\nc=3\r\n")),
            vec![("a", "1"), ("b", "2"), ("c", "3")]
        );
    }

    #[test_guard::test]
    fn crlf_values_are_slices_of_the_text() {
        let text = String::from("a=1\r\nb=2");
        let settings = parse_config(&text);
        let base = text.as_ptr() as usize;
        assert_eq!(settings[0].value.as_ptr() as usize, base + 2);
        assert_eq!(settings[0].value.len(), 1);
        assert_eq!(settings[1].value.as_ptr() as usize, base + 7);
    }

    #[test_guard::test]
    fn indented_comments_are_skipped() {
        assert!(parse_config("  # note\n\t# a = b\n \u{a0}#x=1").is_empty());
    }

    #[test_guard::test]
    fn a_line_with_an_empty_key_is_skipped() {
        assert!(parse_config(" = value").is_empty());
        assert!(parse_config("=").is_empty());
        assert!(parse_config("   =   ").is_empty());
        assert!(parse_config("\t= v").is_empty());
    }

    #[test_guard::test]
    fn lines_with_an_empty_key_do_not_hide_other_settings() {
        assert_eq!(
            pairs(&parse_config("= x\na=1\n=\nb=2")),
            vec![("a", "1"), ("b", "2")]
        );
    }

    #[test_guard::test]
    fn a_hash_after_the_key_does_not_make_a_comment() {
        assert_eq!(pairs(&parse_config("a#b = c")), vec![("a#b", "c")]);
    }
}
