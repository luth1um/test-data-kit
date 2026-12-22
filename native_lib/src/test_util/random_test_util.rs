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
    assert!((0.0..=1.0).contains(&min_unique_ratio));

    let count_unique = (0..LOOP_COUNT_RND_TEST)
        .map(|_| f())
        .collect::<HashSet<_>>()
        .len();
    let unique_ratio = count_unique as f64 / LOOP_COUNT_RND_TEST as f64;

    assert!(
        unique_ratio >= min_unique_ratio,
        "Expected at least {:.0}% unique results, but got {:.2}% ({} unique results out of {})",
        min_unique_ratio * 100.0,
        unique_ratio * 100.0,
        count_unique,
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

pub fn assert_random_content<T: Eq + Hash>(vec: &[T], min_unique_ratio: f64) {
    assert!((0.0..=1.0).contains(&min_unique_ratio));

    let count_unique = vec.iter().collect::<HashSet<_>>().len();
    let unique_ratio = count_unique as f64 / vec.len() as f64;

    assert!(
        unique_ratio >= min_unique_ratio,
        "Expected at least {:.0}% unique elements, but got {:.2}% ({} unique elements out of {})",
        min_unique_ratio * 100.0,
        unique_ratio * 100.0,
        count_unique,
        vec.len()
    );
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
    fn assert_random_does_nothing_when_min_unique_ratio_is_zero() {
        // given
        let func_identical = || 1;

        // when / then
        assert_random(&func_identical, 0.0);
    }

    #[test]
    #[should_panic]
    fn assert_random_panics_when_unique_ratio_is_less_than_zero() {
        // given
        let func = || SystemTime::now();

        // when / then
        assert_random(&func, 0.0 - f64::EPSILON);
    }

    #[test]
    #[should_panic]
    fn assert_random_panics_when_unique_ratio_is_greater_than_one() {
        // given
        let func = || SystemTime::now();

        // when / then
        assert_random(&func, 1.0 + f64::EPSILON);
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
    fn assert_random_result_does_nothing_when_min_unique_ratio_is_zero() {
        // given
        let func_identical = || Ok::<_, String>(1);

        // when / then
        assert_random_result(&func_identical, 0.0);
    }

    #[test]
    #[should_panic]
    fn assert_random_result_panics_when_unique_ratio_is_less_than_zero() {
        // given
        let func = || Ok::<_, String>(SystemTime::now());

        // when / then
        assert_random_result(&func, 0.0 - f64::EPSILON);
    }

    #[test]
    #[should_panic]
    fn assert_random_result_panics_when_unique_ratio_is_greater_than_one() {
        // given
        let func = || Ok::<_, String>(SystemTime::now());

        // when / then
        assert_random_result(&func, 1.0 + f64::EPSILON);
    }

    #[test]
    fn assert_random_content_does_not_panic_when_vec_has_multiple_unique_elements() {
        // given
        let vec = [1, 2, 3];

        // when / then
        assert_random_content(&vec, DEFAULT_MIN_UNIQUE_RATIO);
    }

    #[test]
    #[should_panic(
        expected = "Expected at least 90% unique elements, but got 50.00% (1 unique elements out of 2)"
    )]
    fn assert_random_content_panics_when_vec_only_has_identical_elements() {
        // given
        let vec = [1, 1];

        // when / then
        assert_random_content(&vec, DEFAULT_MIN_UNIQUE_RATIO);
    }

    #[test]
    fn assert_random_content_does_nothing_when_min_unique_ratio_is_zero() {
        // given
        let vec = [2, 2];

        // when / then
        assert_random_content(&vec, 0.0);
    }

    #[test]
    #[should_panic]
    fn assert_random_content_panics_when_unique_ratio_is_less_than_zero() {
        // given
        let vec = [3, 4];

        // when / then
        assert_random_content(&vec, 0.0 - f64::EPSILON);
    }

    #[test]
    #[should_panic]
    fn assert_random_content_panics_when_unique_ratio_is_greater_than_one() {
        // given
        let vec = [5, 6];

        // when / then
        assert_random_content(&vec, 1.0 + f64::EPSILON);
    }
}
