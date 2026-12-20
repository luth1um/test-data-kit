use std::collections::HashSet;
use std::hash::Hash;

pub const LOOP_COUNT_RND_TEST: usize = 1000;
pub const DEFAULT_MIN_UNIQUE_RATIO: f64 = 0.9;

pub fn assert_random<F, T>(f: &F, min_unique_ratio: f64)
where
    F: Fn() -> T,
    T: Hash + Eq,
{
    // TODO: write tests
    let results: HashSet<T> = (0..LOOP_COUNT_RND_TEST).map(|_| f()).collect();
    let unique_ratio = results.len() as f64 / LOOP_COUNT_RND_TEST as f64;

    assert!(
        unique_ratio >= min_unique_ratio,
        "Expected at least {:.0}% unique results, but got {:.2}% ({} unique results out of {})",
        min_unique_ratio * 100.0,
        unique_ratio * 100.0,
        results.len(),
        LOOP_COUNT_RND_TEST
    );
}

pub fn assert_random_result<F, T, E>(f: &F, min_unique_ratio: f64)
where
    F: Fn() -> Result<T, E>,
    T: Hash + Eq,
    E: std::fmt::Debug,
{
    // TODO: write tests
    assert_random(&(|| f().unwrap()), min_unique_ratio);
}
