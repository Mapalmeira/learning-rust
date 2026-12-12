/// A step of a pipeline: any function from `i64` to `i64`, stored on the heap.
///
/// Each closure has its own anonymous type, so a `Vec` can only hold several of them as `Box<dyn Fn>`.
pub type Step = Box<dyn Fn(i64) -> i64>;

/// Exercise 7a. Builds the steps named in `names`, in order.
///
/// The names are `double` (times 2), `inc` (plus 1), `square` and `neg` (change the sign).
/// An unknown name gives `Err("unknown step '<name>'")`.
/// Review of module 4: return the error as soon as one name is unknown.
pub fn build_pipeline(names: &[&str]) -> Result<Vec<Step>, String> {
    todo!()
}

/// Exercise 7b. Passes `value` through every step in order.
pub fn run_pipeline(steps: &[Step], value: i64) -> i64 {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn steps_run_in_order() {
        let steps = build_pipeline(&["inc", "double", "square", "neg"]).unwrap();
        assert_eq!(run_pipeline(&steps, 2), -36);
    }

    #[test]
    fn empty_pipeline_keeps_the_value() {
        let steps = build_pipeline(&[]).unwrap();
        assert_eq!(run_pipeline(&steps, 7), 7);
    }

    #[test]
    fn unknown_step_is_an_error() {
        assert_eq!(
            build_pipeline(&["inc", "triple"]).err(),
            Some("unknown step 'triple'".to_string())
        );
    }
}
