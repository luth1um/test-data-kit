use std::collections::HashSet;
use std::fmt::Debug;
use std::hash::Hash;

pub const LOOP_COUNT_RND_TEST: usize = 1000;
pub const DEFAULT_MIN_UNIQUE_RATIO: f64 = 0.9;

pub fn assert_random<F, T>(f: &F, min_unique_ratio: f64)
where
    F: Fn() -> T,
    T: Hash + Eq,
{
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
    E: Debug,
{
    assert_random(&(|| f().unwrap()), min_unique_ratio);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::time::SystemTime;

    #[test]
    fn assert_random_does_not_panic_when_parameter_has_different_outputs() {
        // given
        // SystemTime::now() is not random but returns different results (good enough for this test)
        let func_different = || SystemTime::now();

        // when / then
        assert_random(&func_different, 0.002);
    }

    #[test]
    #[should_panic(
        expected = "Expected at least 90% unique results, but got 0.10% (1 unique results out of 1000)"
    )]
    fn assert_random_panics_when_parameter_has_equal_outputs() {
        // given
        let func_identical = || 1;

        // when / then
        assert_random(&func_identical, DEFAULT_MIN_UNIQUE_RATIO);
    }

    #[test]
    fn assert_random_does_nothing_when_min_unique_ration_is_zero() {
        // given
        let func_identical = || 1;

        // when / then
        assert_random(&func_identical, 0.0);
    }

    #[test]
    fn assert_random_result_does_not_panic_when_parameter_has_different_outputs() {
        // given
        // SystemTime::now() is not random but returns different results (good enough for this test)
        let func_different = || Ok::<_, String>(SystemTime::now());

        // when / then
        assert_random_result(&func_different, 0.002);
    }

    #[test]
    #[should_panic(
        expected = "Expected at least 90% unique results, but got 0.10% (1 unique results out of 1000)"
    )]
    fn assert_random_result_panics_when_parameter_has_equal_outputs() {
        // given
        let func_identical = || Ok::<_, String>(1);

        // when / then
        assert_random_result(&func_identical, DEFAULT_MIN_UNIQUE_RATIO);
    }

    #[test]
    fn assert_random_result_does_nothing_when_min_unique_ration_is_zero() {
        // given
        let func_identical = || Ok::<_, String>(1);

        // when / then
        assert_random_result(&func_identical, 0.0);
    }
}
