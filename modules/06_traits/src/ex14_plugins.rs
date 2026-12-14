/// A step that transforms a number.
pub trait Plugin {
    /// Returns the plugin's name.
    fn name(&self) -> String;
    /// Transforms `value`.
    fn apply(&self, value: i64) -> i64;
}

/// Multiplies by 2. Its name is `"double"`.
pub struct Double;

/// Adds a fixed amount. Its name is `"add <amount>"`, for example `"add 3"`.
pub struct AddN(pub i64);

/// Exercise 14a.
impl Plugin for Double {
    fn name(&self) -> String {
        todo!()
    }

    fn apply(&self, value: i64) -> i64 {
        todo!()
    }
}

/// Exercise 14b.
impl Plugin for AddN {
    fn name(&self) -> String {
        todo!()
    }

    fn apply(&self, value: i64) -> i64 {
        todo!()
    }
}

/// Exercise 14c. Runs `value` through every plugin in order and returns the result.
pub fn run_plugins(plugins: &[Box<dyn Plugin>], value: i64) -> i64 {
    todo!()
}

/// Exercise 14d. Returns the names of the plugins joined with `" -> "`, for example `"double -> add 3"`. An empty list gives `""`.
pub fn describe_plugins(plugins: &[Box<dyn Plugin>]) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A plugin defined outside the exercise: negation.
    struct Negate;

    impl Plugin for Negate {
        fn name(&self) -> String {
            "negate".to_string()
        }

        fn apply(&self, value: i64) -> i64 {
            -value
        }
    }

    fn pipeline() -> Vec<Box<dyn Plugin>> {
        vec![Box::new(Double), Box::new(AddN(3)), Box::new(Double)]
    }

    #[test_guard::test]
    fn plugins_run_in_order() {
        assert_eq!(run_plugins(&pipeline(), 5), 26);
    }

    #[test_guard::test]
    fn no_plugins_keep_the_value() {
        assert_eq!(run_plugins(&[], 5), 5);
    }

    #[test_guard::test]
    fn plugin_names_are_joined() {
        assert_eq!(describe_plugins(&pipeline()), "double -> add 3 -> double");
    }

    #[test_guard::test]
    fn double_name_and_effect() {
        assert_eq!(Double.name(), "double");
        assert_eq!(Double.apply(21), 42);
    }

    #[test_guard::test]
    fn double_of_zero_and_of_a_negative_number() {
        assert_eq!(Double.apply(0), 0);
        assert_eq!(Double.apply(-7), -14);
    }

    #[test_guard::test]
    fn add_n_name_shows_the_amount() {
        assert_eq!(AddN(3).name(), "add 3");
        assert_eq!(AddN(0).name(), "add 0");
        assert_eq!(AddN(-2).name(), "add -2");
        assert_eq!(AddN(1000).name(), "add 1000");
    }

    #[test_guard::test]
    fn add_n_adds_its_amount() {
        assert_eq!(AddN(3).apply(10), 13);
        assert_eq!(AddN(0).apply(10), 10);
        assert_eq!(AddN(-4).apply(10), 6);
        assert_eq!(AddN(5).apply(-10), -5);
    }

    #[test_guard::test]
    fn plugins_work_through_trait_objects() {
        let plugins: Vec<Box<dyn Plugin>> = vec![Box::new(Double), Box::new(AddN(1))];
        let names: Vec<String> = plugins.iter().map(|p| p.name()).collect();
        let results: Vec<i64> = plugins.iter().map(|p| p.apply(10)).collect();
        assert_eq!(names, vec!["double", "add 1"]);
        assert_eq!(results, vec![20, 11]);
    }

    #[test_guard::test]
    fn the_order_of_the_plugins_matters() {
        let double_then_add: Vec<Box<dyn Plugin>> = vec![Box::new(Double), Box::new(AddN(3))];
        let add_then_double: Vec<Box<dyn Plugin>> = vec![Box::new(AddN(3)), Box::new(Double)];
        assert_eq!(run_plugins(&double_then_add, 5), 13);
        assert_eq!(run_plugins(&add_then_double, 5), 16);
    }

    #[test_guard::test]
    fn a_single_plugin_is_applied_once() {
        let plugins: Vec<Box<dyn Plugin>> = vec![Box::new(AddN(7))];
        assert_eq!(run_plugins(&plugins, 1), 8);
    }

    #[test_guard::test]
    fn the_same_plugin_can_appear_several_times() {
        let plugins: Vec<Box<dyn Plugin>> =
            vec![Box::new(Double), Box::new(Double), Box::new(Double)];
        assert_eq!(run_plugins(&plugins, 1), 8);
    }

    #[test_guard::test]
    fn plugins_run_on_negative_and_zero_input() {
        assert_eq!(run_plugins(&pipeline(), 0), 6);
        assert_eq!(run_plugins(&pipeline(), -5), -14);
    }

    #[test_guard::test]
    fn plugins_defined_by_the_caller_take_part_in_the_pipeline() {
        let plugins: Vec<Box<dyn Plugin>> =
            vec![Box::new(AddN(1)), Box::new(Negate), Box::new(Double)];
        assert_eq!(run_plugins(&plugins, 4), -10);
        assert_eq!(describe_plugins(&plugins), "add 1 -> negate -> double");
    }

    #[test_guard::test]
    fn describing_no_plugins_gives_an_empty_text() {
        assert_eq!(describe_plugins(&[]), "");
    }

    #[test_guard::test]
    fn describing_one_plugin_has_no_separator() {
        let plugins: Vec<Box<dyn Plugin>> = vec![Box::new(Double)];
        assert_eq!(describe_plugins(&plugins), "double");
    }

    #[test_guard::test]
    fn describing_two_plugins_uses_the_arrow_separator() {
        let plugins: Vec<Box<dyn Plugin>> = vec![Box::new(AddN(-2)), Box::new(Double)];
        assert_eq!(describe_plugins(&plugins), "add -2 -> double");
    }
}
