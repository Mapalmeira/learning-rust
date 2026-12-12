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
///
/// Review of exercise 3: a slice of trait objects holds plugins of different types.
/// Review of module 5: `fold` passes the running value from one plugin to the next.
pub fn run_plugins(plugins: &[Box<dyn Plugin>], value: i64) -> i64 {
    todo!()
}

/// Exercise 14d. Returns the names of the plugins joined with `" -> "`, for example `"double -> add 3"`.
pub fn describe_plugins(plugins: &[Box<dyn Plugin>]) -> String {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pipeline() -> Vec<Box<dyn Plugin>> {
        vec![Box::new(Double), Box::new(AddN(3)), Box::new(Double)]
    }

    #[test]
    fn plugins_run_in_order() {
        assert_eq!(run_plugins(&pipeline(), 5), 26);
    }

    #[test]
    fn no_plugins_keep_the_value() {
        assert_eq!(run_plugins(&[], 5), 5);
    }

    #[test]
    fn plugin_names_are_joined() {
        assert_eq!(describe_plugins(&pipeline()), "double -> add 3 -> double");
    }
}
