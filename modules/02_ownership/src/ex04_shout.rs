/// Exercise 4. Takes ownership of `text` and returns it in upper case.
///
/// After the call the caller can no longer use the string it passed in: it was moved.
pub fn shout(text: String) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shout_returns_upper_case() {
        assert_eq!(shout(String::from("hi there")), "HI THERE");
    }
}
