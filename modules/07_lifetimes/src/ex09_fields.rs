/// An iterator over the comma-separated fields of one line, such as `"a,b,,c"`.
///
/// Like `Parser` in exercise 3, it stores a slice of the line, but this time it implements `Iterator`
/// (review of module 6), so it can be used in a `for` loop and with `collect`.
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
/// `rest` is `None` once the last field has been returned. `Option::take` moves the value out
/// and leaves `None` behind.
impl<'a> Iterator for Fields<'a> {
    type Item = &'a str;

    fn next(&mut self) -> Option<&'a str> {
        todo!()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn fields_are_yielded_trimmed() {
        assert_eq!(Fields::new(" a , b,c ").collect::<Vec<_>>(), vec!["a", "b", "c"]);
    }

    #[test]
    fn empty_fields_are_kept() {
        assert_eq!(Fields::new("a,,b,").collect::<Vec<_>>(), vec!["a", "", "b", ""]);
    }

    #[test]
    fn empty_line_has_one_empty_field() {
        assert_eq!(Fields::new("").collect::<Vec<_>>(), vec![""]);
    }

    #[test]
    fn fields_outlive_the_iterator() {
        let line = String::from("x,y");
        let first = {
            let mut fields = Fields::new(&line);
            fields.next()
        };
        assert_eq!(first, Some("x"));
    }
}
