/// Exercise 12. Returns a reference to the element of `items` with the highest score, or `None` when `items` is empty.
/// On a tie the first such element wins.
pub fn max_by_score<'a, T>(items: &'a [T], score: impl Fn(&T) -> i64) -> Option<&'a T> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn highest_scoring_string() {
        let words = ["pear", "fig", "banana"];
        assert_eq!(max_by_score(&words, |w| w.len() as i64), Some(&"banana"));
    }

    #[test_guard::test]
    fn first_wins_on_a_tie() {
        let pairs = [(1, 'a'), (3, 'b'), (3, 'c')];
        assert_eq!(max_by_score(&pairs, |p| p.0), Some(&(3, 'b')));
    }

    #[test_guard::test]
    fn negative_scores() {
        let numbers = [5, -2, 9];
        assert_eq!(max_by_score(&numbers, |&n| -n), Some(&-2));
    }

    #[test_guard::test]
    fn no_items() {
        assert_eq!(
            max_by_score(&Vec::<String>::new(), |s| s.len() as i64),
            None
        );
    }

    #[test_guard::test]
    fn single_item_is_the_maximum() {
        let items = [7];
        assert!(std::ptr::eq(
            max_by_score(&items, |&n| n).unwrap(),
            &items[0]
        ));
    }

    #[test_guard::test]
    fn maximum_at_the_first_position() {
        assert_eq!(max_by_score(&[9, 3, 5], |&n| n), Some(&9));
    }

    #[test_guard::test]
    fn maximum_at_the_last_position() {
        assert_eq!(max_by_score(&[3, 5, 9], |&n| n), Some(&9));
    }

    #[test_guard::test]
    fn all_equal_scores_pick_the_first_element() {
        let items = [10, 20, 30];
        assert!(std::ptr::eq(
            max_by_score(&items, |_| 1).unwrap(),
            &items[0]
        ));
    }

    #[test_guard::test]
    fn a_tie_in_the_middle_keeps_the_earlier_element() {
        let items = [(1, 'a'), (5, 'b'), (5, 'c'), (2, 'd')];
        assert!(std::ptr::eq(
            max_by_score(&items, |p| p.0).unwrap(),
            &items[1]
        ));
    }

    #[test_guard::test]
    fn all_negative_scores_pick_the_least_negative() {
        assert_eq!(max_by_score(&[-5, -1, -9], |&n| n), Some(&-1));
    }

    #[test_guard::test]
    fn scores_at_the_bounds_of_i64() {
        assert_eq!(
            max_by_score(&[0, 1, 2], |&n| if n == 1 { i64::MAX } else { 0 }),
            Some(&1)
        );
        assert_eq!(
            max_by_score(&[0, 1, 2], |&n| if n == 1 { i64::MIN } else { 0 }),
            Some(&0)
        );
    }

    #[test_guard::test]
    fn all_scores_equal_to_the_minimum_still_give_an_element() {
        let items = [1, 2, 3];
        assert!(std::ptr::eq(
            max_by_score(&items, |_| i64::MIN).unwrap(),
            &items[0]
        ));
    }

    #[test_guard::test]
    fn a_single_item_with_the_minimum_score_is_returned() {
        assert_eq!(max_by_score(&["x"], |_| i64::MIN), Some(&"x"));
    }

    #[test_guard::test]
    fn the_result_refers_to_the_element_in_the_slice() {
        let items = vec![String::from("a"), String::from("ccc"), String::from("bb")];
        let best = max_by_score(&items, |s| s.len() as i64).unwrap();
        assert!(std::ptr::eq(best, &items[1]));
    }

    #[test_guard::test]
    fn the_result_outlives_the_score_function() {
        let items = [1, 5, 3];
        let best = {
            let offset = 10;
            let score = move |&n: &i32| i64::from(n) + offset;
            max_by_score(&items, score)
        };
        assert_eq!(best, Some(&5));
    }

    #[test_guard::test]
    fn works_with_non_copy_items() {
        let items = vec![vec![1], vec![1, 2, 3], vec![1, 2]];
        assert_eq!(
            max_by_score(&items, |v| v.len() as i64),
            Some(&vec![1, 2, 3])
        );
    }

    #[test_guard::test]
    fn score_can_ignore_the_natural_order() {
        assert_eq!(max_by_score(&[1, 2, 3], |&n| -(n as i64)), Some(&1));
    }
}
