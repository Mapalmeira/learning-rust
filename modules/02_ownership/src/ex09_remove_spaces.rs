/// Exercise 9. Removes every space from `text`, changing the caller's string.
pub fn remove_spaces(text: &mut String) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn spaces_are_removed_everywhere() {
        let mut text = String::from(" a b  c ");
        remove_spaces(&mut text);
        assert_eq!(text, "abc");
    }

    #[test]
    fn text_without_spaces_is_unchanged() {
        let mut text = String::from("rust");
        remove_spaces(&mut text);
        assert_eq!(text, "rust");
    }
}
