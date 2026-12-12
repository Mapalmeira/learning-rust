/// Exercise 8. Splits `text` at the first `separator` into the part before and the part after it,
/// or returns `None` when `separator` does not occur.
///
/// Both parts borrow from `text`, so the tuple carries `text`'s lifetime: `Option<(&'a str, &'a str)>`.
/// Write it with `find` and slicing rather than `split_once`. Remember that `char::len_utf8` gives
/// the size of the separator in bytes, which matters for characters such as `'→'`.
pub fn split_pair<'a>(text: &'a str, separator: char) -> Option<(&'a str, &'a str)> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn split_at_the_first_separator() {
        assert_eq!(split_pair("a:b:c", ':'), Some(("a", "b:c")));
    }

    #[test]
    fn split_with_a_multibyte_separator() {
        assert_eq!(split_pair("left→right", '→'), Some(("left", "right")));
    }

    #[test]
    fn split_without_separator() {
        assert_eq!(split_pair("abc", ':'), None);
    }
}
