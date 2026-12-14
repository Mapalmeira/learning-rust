/// Exercise 8. Splits `text` at the first `separator` into the part before and the part after it,
/// or returns `None` when `separator` does not occur.
///
/// Do not use `split_once`. The separator may be a multibyte character such as `'→'`.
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
