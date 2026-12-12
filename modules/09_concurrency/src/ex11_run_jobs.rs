use std::thread;

/// A unit of work that can be sent to another thread and run once.
///
/// `FnOnce` because a job runs only once, `Send` because it moves to another thread,
/// and `Box<dyn ...>` (module 8) so that jobs of different closure types fit in one `Vec`.
pub type Job = Box<dyn FnOnce() -> i64 + Send>;

/// Exercise 11. Runs every job in its own thread and returns their results in the order of `jobs`.
///
/// Calling a boxed `FnOnce` consumes the box: `job()` works once you own it.
pub fn run_jobs(jobs: Vec<Job>) -> Vec<i64> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn results_keep_the_order_of_the_jobs() {
        let owned = vec![1, 2, 3];
        let jobs: Vec<Job> = vec![
            Box::new(|| 40 + 2),
            Box::new(move || owned.iter().sum()),
            Box::new(|| {
                thread::sleep(std::time::Duration::from_millis(20));
                -1
            }),
        ];
        assert_eq!(run_jobs(jobs), vec![42, 6, -1]);
    }

    #[test]
    fn no_jobs() {
        assert!(run_jobs(vec![]).is_empty());
    }
}
