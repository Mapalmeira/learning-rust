/// Exercise 10. Converts a score from 0 to 100 into a letter grade.
///
/// 90 to 100 give `'A'`, 80 to 89 give `'B'`, 70 to 79 give `'C'`, 60 to 69 give `'D'`, and lower scores give `'F'`.
/// Practice: `match` on inclusive ranges such as `90..=100`. A `char` literal uses single quotes.
///
/// # Panics
/// Panics when `score` is above 100, with a message that contains `score <= 100`.
pub fn letter_grade(score: u8) -> char {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn grade_boundaries() {
        assert_eq!(
            [100, 90, 89, 80, 79, 70, 69, 60, 59, 0].map(letter_grade),
            ['A', 'A', 'B', 'B', 'C', 'C', 'D', 'D', 'F', 'F']
        );
    }

    #[test]
    #[should_panic(expected = "score <= 100")]
    fn grade_rejects_scores_above_one_hundred() {
        letter_grade(101);
    }
}
