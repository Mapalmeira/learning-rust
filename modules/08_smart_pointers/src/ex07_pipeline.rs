/// A step of a pipeline: any function from `i64` to `i64`, stored on the heap.
pub type Step = Box<dyn Fn(i64) -> i64>;

/// Exercise 7a. Builds the steps named in `names`, in order.
///
/// The names are `double` (times 2), `inc` (plus 1), `square` and `neg` (change the sign).
/// An unknown name gives `Err("unknown step '<name>'")`; the first unknown name is the one reported.
pub fn build_pipeline(names: &[&str]) -> Result<Vec<Step>, String> {
    todo!()
}

/// Exercise 7b. Passes `value` through every step in order.
/// An empty slice of steps returns `value` unchanged. No step overflows an `i64`.
pub fn run_pipeline(steps: &[Step], value: i64) -> i64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_run_in_order() {
        test_guard::bounded(|| {
            let steps = build_pipeline(&["inc", "double", "square", "neg"]).unwrap();
            assert_eq!(run_pipeline(&steps, 2), -36);
        });
    }

    #[test]
    fn empty_pipeline_keeps_the_value() {
        test_guard::bounded(|| {
            let steps = build_pipeline(&[]).unwrap();
            assert_eq!(run_pipeline(&steps, 7), 7);
        });
    }

    #[test]
    fn unknown_step_is_an_error() {
        test_guard::bounded(|| {
            assert_eq!(
                build_pipeline(&["inc", "triple"]).err(),
                Some("unknown step 'triple'".to_string())
            );
        });
    }

    fn run(names: &[&str], value: i64) -> i64 {
        run_pipeline(&build_pipeline(names).unwrap(), value)
    }

    #[test]
    fn each_step_on_its_own() {
        test_guard::bounded(|| {
            let table = [
                ("double", 5, 10),
                ("double", -5, -10),
                ("inc", 5, 6),
                ("inc", -1, 0),
                ("square", 4, 16),
                ("square", -3, 9),
                ("neg", 5, -5),
                ("neg", -5, 5),
                ("neg", 0, 0),
            ];
            for (name, input, expected) in table {
                assert_eq!(run(&[name], input), expected, "{name}({input})");
            }
        });
    }

    #[test]
    fn square_of_zero_and_one() {
        test_guard::bounded(|| {
            assert_eq!((run(&["square"], 0), run(&["square"], 1)), (0, 1));
        });
    }

    #[test]
    fn order_of_steps_changes_the_result() {
        test_guard::bounded(|| {
            assert_eq!(run(&["inc", "double"], 3), 8);
            assert_eq!(run(&["double", "inc"], 3), 7);
            assert_eq!(run(&["inc", "square"], 2), 9);
            assert_eq!(run(&["square", "inc"], 2), 5);
        });
    }

    #[test]
    fn the_same_step_can_be_used_several_times() {
        test_guard::bounded(|| {
            assert_eq!(run(&["double", "double", "double"], 1), 8);
            assert_eq!(run(&["neg", "neg"], 6), 6);
            assert_eq!(run(&["inc", "inc", "inc"], 0), 3);
        });
    }

    #[test]
    fn number_of_steps_matches_the_names() {
        test_guard::bounded(|| {
            assert_eq!(build_pipeline(&[]).unwrap().len(), 0);
            assert_eq!(build_pipeline(&["inc", "inc", "neg"]).unwrap().len(), 3);
        });
    }

    #[test]
    fn pipeline_can_run_more_than_once() {
        test_guard::bounded(|| {
            let steps = build_pipeline(&["double", "inc"]).unwrap();
            assert_eq!(run_pipeline(&steps, 1), 3);
            assert_eq!(run_pipeline(&steps, 10), 21);
            assert_eq!(run_pipeline(&steps, 1), 3);
        });
    }

    #[test]
    fn empty_pipeline_keeps_negative_and_extreme_values() {
        test_guard::bounded(|| {
            let steps: Vec<Step> = Vec::new();
            assert_eq!(run_pipeline(&steps, -4), -4);
            assert_eq!(run_pipeline(&steps, i64::MAX), i64::MAX);
            assert_eq!(run_pipeline(&steps, i64::MIN), i64::MIN);
        });
    }

    #[test]
    fn steps_built_by_hand_run_in_slice_order() {
        test_guard::bounded(|| {
            let steps: Vec<Step> = vec![Box::new(|x| x - 1), Box::new(|x| x * 10)];
            assert_eq!(run_pipeline(&steps, 5), 40);
        });
    }

    #[test]
    fn negation_at_the_boundaries() {
        test_guard::bounded(|| {
            assert_eq!(run(&["neg"], i64::MAX), -i64::MAX);
            assert_eq!(run(&["inc", "neg"], i64::MAX - 1), -i64::MAX);
        });
    }

    #[test]
    fn unknown_name_alone_is_an_error() {
        test_guard::bounded(|| {
            assert_eq!(
                build_pipeline(&["triple"]).err(),
                Some("unknown step 'triple'".to_string())
            );
        });
    }

    #[test]
    fn the_first_unknown_name_is_reported() {
        test_guard::bounded(|| {
            assert_eq!(
                build_pipeline(&["inc", "foo", "bar"]).err(),
                Some("unknown step 'foo'".to_string())
            );
        });
    }

    #[test]
    fn an_unknown_name_first_is_reported_before_valid_ones() {
        test_guard::bounded(|| {
            assert_eq!(
                build_pipeline(&["nope", "inc"]).err(),
                Some("unknown step 'nope'".to_string())
            );
        });
    }

    #[test]
    fn names_are_matched_exactly() {
        test_guard::bounded(|| {
            for name in ["Double", "INC", " inc", "inc ", "", "dou ble", "squar"] {
                assert_eq!(
                    build_pipeline(&[name]).err(),
                    Some(format!("unknown step '{name}'")),
                    "name {name:?}"
                );
            }
        });
    }

    #[test]
    fn unknown_name_with_non_ascii_characters_is_reported_whole() {
        test_guard::bounded(|| {
            assert_eq!(
                build_pipeline(&["dóuble"]).err(),
                Some("unknown step 'dóuble'".to_string())
            );
        });
    }
}
