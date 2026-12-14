/// Exercise 10. Converts a score from 0 to 100 into a letter grade.
///
/// 90 to 100 give `'A'`, 80 to 89 give `'B'`, 70 to 79 give `'C'`, 60 to 69 give `'D'`, and lower scores give `'F'`.
///
/// # Panics
/// Panics when `score` is above 100, with a message that contains `score <= 100`.
pub fn letter_grade(score: u8) -> char {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn grade_boundaries() {
        assert_eq!(
            [100, 90, 89, 80, 79, 70, 69, 60, 59, 0].map(letter_grade),
            ['A', 'A', 'B', 'B', 'C', 'C', 'D', 'D', 'F', 'F']
        );
    }

    #[test_guard::test]
    #[should_panic(expected = "score <= 100")]
    fn grade_rejects_scores_above_one_hundred() {
        letter_grade(101);
    }

    #[test_guard::test]
    fn grade_every_score_of_the_a_band() {
        for score in 90..=100 {
            assert_eq!(letter_grade(score), 'A', "score = {score}");
        }
    }

    #[test_guard::test]
    fn grade_every_score_of_the_b_band() {
        for score in 80..=89 {
            assert_eq!(letter_grade(score), 'B', "score = {score}");
        }
    }

    #[test_guard::test]
    fn grade_every_score_of_the_c_band() {
        for score in 70..=79 {
            assert_eq!(letter_grade(score), 'C', "score = {score}");
        }
    }

    #[test_guard::test]
    fn grade_every_score_of_the_d_band() {
        for score in 60..=69 {
            assert_eq!(letter_grade(score), 'D', "score = {score}");
        }
    }

    #[test_guard::test]
    fn grade_every_score_of_the_f_band() {
        for score in 0..=59 {
            assert_eq!(letter_grade(score), 'F', "score = {score}");
        }
    }

    #[test_guard::test]
    #[should_panic(expected = "score <= 100")]
    fn grade_rejects_the_largest_u8() {
        letter_grade(u8::MAX);
    }
}
