/// Exercise 4. Takes ownership of `text` and returns it in upper case.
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
