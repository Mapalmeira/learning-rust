/// Exercise 5. Returns `true` when `a` and `b` contain the same letters, ignoring case, spaces and punctuation.
///
/// `"Dormitory"` and `"dirty room!"` are anagrams.
pub fn is_anagram(a: &str, b: &str) -> bool {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn anagram_ignores_case_spaces_and_punctuation() {
        assert!(is_anagram("Dormitory", "dirty room!"));
    }

    #[test]
    fn different_letters_are_not_anagrams() {
        assert!(!is_anagram("rust", "rusty"));
    }
}
