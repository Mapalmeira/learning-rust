/// Exercise 3. Appends `!` to the end of `text`, changing the caller's string.
pub fn append_exclamation(text: &mut String) {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn exclamation_changes_the_callers_string() {
        let mut text = String::from("hi");
        append_exclamation(&mut text);
        assert_eq!(text, "hi!");
    }
}
