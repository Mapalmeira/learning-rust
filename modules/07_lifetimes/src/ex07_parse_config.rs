/// One `key = value` setting. Both fields borrow from the configuration text.
#[derive(Debug, PartialEq)]
pub struct Setting<'a> {
    pub key: &'a str,
    pub value: &'a str,
}

/// Exercise 7. Parses a configuration text with one `key = value` setting per line.
///
/// Keys and values are trimmed. Blank lines, lines starting with `#` and lines without `=` are skipped.
/// Review of module 4 (`split_once`) and module 5 (`filter_map`). The settings borrow from `text`,
/// so no string is copied and the result cannot outlive `text`.
pub fn parse_config<'a>(text: &'a str) -> Vec<Setting<'a>> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn settings_are_parsed_in_order() {
        let text = "name = demo\n# a comment\n\nport=8080\nnot a setting";
        assert_eq!(
            parse_config(text),
            vec![
                Setting { key: "name", value: "demo" },
                Setting { key: "port", value: "8080" }
            ]
        );
    }

    #[test]
    fn settings_point_into_the_text() {
        let text = String::from("a=b");
        let settings = parse_config(&text);
        assert!(std::ptr::eq(settings[0].key, &text[0..1]));
    }

    #[test]
    fn empty_text_has_no_settings() {
        assert!(parse_config("").is_empty());
    }
}
