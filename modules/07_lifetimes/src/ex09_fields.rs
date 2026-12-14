/// An iterator over the comma-separated fields of one line, such as `"a,b,,c"`.
pub struct Fields<'a> {
    rest: Option<&'a str>,
}

impl<'a> Fields<'a> {
    /// Creates an iterator over the fields of `line`. An empty line has one empty field.
    pub fn new(line: &'a str) -> Self {
        Fields { rest: Some(line) }
    }
}

/// Exercise 9. Yields each field in order, trimmed, with `'a` as its lifetime. Empty fields are yielded too.
///
/// `rest` is `None` once the last field has been returned.
impl<'a> Iterator for Fields<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn fields_are_yielded_trimmed() {
        assert_eq!(
            Fields::new(" a , b,c ").take(100).collect::<Vec<_>>(),
            vec!["a", "b", "c"]
        );
    }

    #[test_guard::test]
    fn empty_fields_are_kept() {
        assert_eq!(
            Fields::new("a,,b,").take(100).collect::<Vec<_>>(),
            vec!["a", "", "b", ""]
        );
    }

    #[test_guard::test]
    fn empty_line_has_one_empty_field() {
        assert_eq!(Fields::new("").take(100).collect::<Vec<_>>(), vec![""]);
    }

    #[test_guard::test]
    fn fields_outlive_the_iterator() {
        let line = String::from("x,y");
        let first = {
            let mut fields = Fields::new(&line);
            fields.next()
        };
        assert_eq!(first, Some("x"));
    }

    #[test_guard::test]
    fn a_line_without_commas_has_one_field() {
        assert_eq!(
            Fields::new("abc").take(100).collect::<Vec<_>>(),
            vec!["abc"]
        );
    }

    #[test_guard::test]
    fn a_single_comma_has_two_empty_fields() {
        assert_eq!(Fields::new(",").take(100).collect::<Vec<_>>(), vec!["", ""]);
    }

    #[test_guard::test]
    fn a_leading_comma_gives_a_leading_empty_field() {
        assert_eq!(
            Fields::new(",a").take(100).collect::<Vec<_>>(),
            vec!["", "a"]
        );
    }

    #[test_guard::test]
    fn repeated_commas_give_empty_fields() {
        assert_eq!(
            Fields::new("a,,,b").take(100).collect::<Vec<_>>(),
            vec!["a", "", "", "b"]
        );
    }

    #[test_guard::test]
    fn whitespace_only_fields_become_empty() {
        assert_eq!(
            Fields::new(" ,\t, ").take(100).collect::<Vec<_>>(),
            vec!["", "", ""]
        );
        assert_eq!(Fields::new("   ").take(100).collect::<Vec<_>>(), vec![""]);
    }

    #[test_guard::test]
    fn tabs_around_fields_are_trimmed() {
        assert_eq!(
            Fields::new("\ta\t,\tb c\t").take(100).collect::<Vec<_>>(),
            vec!["a", "b c"]
        );
    }

    #[test_guard::test]
    fn inner_spaces_are_kept() {
        assert_eq!(
            Fields::new("a b , c  d").take(100).collect::<Vec<_>>(),
            vec!["a b", "c  d"]
        );
    }

    #[test_guard::test]
    fn the_iterator_stays_finished() {
        let mut fields = Fields::new("a,b");
        assert_eq!((fields.next(), fields.next()), (Some("a"), Some("b")));
        assert_eq!(
            (fields.next(), fields.next(), fields.next()),
            (None, None, None)
        );
    }

    #[test_guard::test]
    fn an_empty_line_yields_one_field_then_ends() {
        let mut fields = Fields::new("");
        assert_eq!((fields.next(), fields.next()), (Some(""), None));
    }

    #[test_guard::test]
    fn a_trailing_comma_yields_a_last_empty_field_then_ends() {
        let mut fields = Fields::new("a,");
        assert_eq!(
            (fields.next(), fields.next(), fields.next()),
            (Some("a"), Some(""), None)
        );
    }

    #[test_guard::test]
    fn multibyte_fields() {
        assert_eq!(
            Fields::new("é, →,🦀x ,ñ").take(100).collect::<Vec<_>>(),
            vec!["é", "→", "🦀x", "ñ"]
        );
    }

    #[test_guard::test]
    fn fields_are_slices_of_the_line() {
        let line = String::from(" ab , cd");
        let fields: Vec<&str> = Fields::new(&line).take(100).collect();
        let base = line.as_ptr() as usize;
        assert_eq!(fields[0].as_ptr() as usize, base + 1);
        assert_eq!(fields[1].as_ptr() as usize, base + 6);
    }

    #[test_guard::test]
    fn all_fields_outlive_the_iterator() {
        let line = String::from("x, y ,z");
        let all: Vec<&str>;
        {
            let fields = Fields::new(&line);
            all = fields.take(100).collect();
        }
        assert_eq!(all, vec!["x", "y", "z"]);
    }
}
