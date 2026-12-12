/// Exercise 12. Returns a reference to the element of `items` with the highest score, or `None` when `items` is empty.
/// On a tie the first such element wins.
///
/// Review of modules 5 and 6: a generic function that takes a closure. The result borrows from `items`,
/// hence `'a` on both. The closure receives `&T` and is only used during the call, so it needs no lifetime.
pub fn max_by_score<'a, T>(items: &'a [T], score: impl Fn(&T) -> i64) -> Option<&'a T> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn highest_scoring_string() {
        let words = ["pear", "fig", "banana"];
        assert_eq!(max_by_score(&words, |w| w.len() as i64), Some(&"banana"));
    }

    #[test]
    fn first_wins_on_a_tie() {
        let pairs = [(1, 'a'), (3, 'b'), (3, 'c')];
        assert_eq!(max_by_score(&pairs, |p| p.0), Some(&(3, 'b')));
    }

    #[test]
    fn negative_scores() {
        let numbers = [5, -2, 9];
        assert_eq!(max_by_score(&numbers, |&n| -n), Some(&-2));
    }

    #[test]
    fn no_items() {
        assert_eq!(max_by_score(&Vec::<String>::new(), |s| s.len() as i64), None);
    }
}
