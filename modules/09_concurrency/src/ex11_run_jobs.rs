use std::thread;

/// A unit of work that can be sent to another thread and run once.
pub type Job = Box<dyn FnOnce() -> i64 + Send>;

/// Exercise 11. Runs every job in its own thread and returns their results in the order of `jobs`.
pub fn run_jobs(jobs: Vec<Job>) -> Vec<i64> {
    todo!()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test_guard::test]
    fn results_keep_the_order_of_the_jobs() {
        let owned = vec![1, 2, 3];
        let jobs: Vec<Job> = vec![
            Box::new(|| 40 + 2),
            Box::new(move || owned.iter().sum()),
            Box::new(|| -1),
        ];
        assert_eq!(run_jobs(jobs), vec![42, 6, -1]);
    }

    #[test_guard::test]
    fn no_jobs() {
        assert!(run_jobs(vec![]).is_empty());
    }

    #[test_guard::test]
    fn one_job() {
        assert_eq!(run_jobs(vec![Box::new(|| 5)]), vec![5]);
    }

    #[test_guard::test]
    fn results_keep_the_order_when_the_first_job_finishes_last() {
        // The first job can only finish after the last one has run, so the
        // jobs must run in their own threads and the results must still be
        // returned in the order of the jobs.
        let (tx, rx) = std::sync::mpsc::channel::<()>();
        let jobs: Vec<Job> = vec![
            Box::new(move || {
                if rx.recv_timeout(std::time::Duration::from_secs(5)).is_ok() {
                    1
                } else {
                    -1
                }
            }),
            Box::new(|| 2),
            Box::new(move || {
                tx.send(()).unwrap();
                3
            }),
        ];
        assert_eq!(run_jobs(jobs), vec![1, 2, 3]);
    }

    #[test_guard::test]
    fn extreme_and_negative_results() {
        let jobs: Vec<Job> = vec![Box::new(|| i64::MAX), Box::new(|| i64::MIN), Box::new(|| 0)];
        assert_eq!(run_jobs(jobs), vec![i64::MAX, i64::MIN, 0]);
    }

    #[test_guard::test]
    fn jobs_that_own_their_data() {
        let words = vec!["a".to_string(), "bcd".to_string(), String::new()];
        let jobs: Vec<Job> = words
            .into_iter()
            .map(|w| Box::new(move || w.len() as i64) as Job)
            .collect();
        assert_eq!(run_jobs(jobs), vec![1, 3, 0]);
    }

    #[test_guard::test]
    fn many_jobs_in_order() {
        let jobs: Vec<Job> = (0..100_i64)
            .map(|i| Box::new(move || i * 10) as Job)
            .collect();
        let expected: Vec<i64> = (0..100).map(|i| i * 10).collect();
        assert_eq!(run_jobs(jobs), expected);
    }

    #[test_guard::test]
    fn equal_results_are_all_kept() {
        let jobs: Vec<Job> = (0..4).map(|_| Box::new(|| 7_i64) as Job).collect();
        assert_eq!(run_jobs(jobs), vec![7, 7, 7, 7]);
    }
}
