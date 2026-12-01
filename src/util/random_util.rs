use getrandom::fill;

pub const ALL_DIGITS: &[&str] = &["0", "1", "2", "3", "4", "5", "6", "7", "8", "9"];
pub const ALL_LETTERS: &[&str] = &[
    "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S",
    "T", "U", "V", "W", "X", "Y", "Z",
];
pub const ALL_DIGITS_ALL_LETTERS: &[&str] = &[
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F", "G", "H", "I",
    "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z",
];

pub fn push_random_chars(
    string_to_expand: &mut String,
    allowed_chars: &[&str],
    len: usize,
) -> Result<(), String> {
    // TODO: write tests
    for _ in 0..len {
        string_to_expand.push_str(random_element(allowed_chars)?);
    }
    Ok(())
}

fn random_element<T>(elements: &[T]) -> Result<&T, String> {
    if elements.is_empty() {
        return Err("Cannot choose an element from an empty vector".to_owned());
    }

    let pos = random_in_range(0, elements.len())?;

    elements
        .get(pos)
        .ok_or_else(|| "random position is out of bounds".to_owned())
}

fn random_in_range(lower: usize, upper: usize) -> Result<usize, String> {
    assert!(lower < upper, "range must be non-empty");

    let mut bytes = [0u8; size_of::<usize>()];
    fill(&mut bytes).map_err(|err| err.to_string())?;

    let n = usize::from_ne_bytes(bytes);
    Ok(lower + n % (upper - lower))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::test_constants::LOOP_COUNT_RND_TEST;
    use std::collections::HashSet;

    #[test]
    fn all_digits_contains_10_elements() {
        assert_eq!(ALL_DIGITS.len(), 10);
    }

    #[test]
    fn all_digits_contains_only_chars_from_0_to_9() {
        for element in ALL_DIGITS {
            assert!(*element >= "0");
            assert!(*element <= "9");
        }
    }

    #[test]
    fn all_digits_only_contains_unique_elements() {
        // given
        let mut unique_elements: HashSet<&str> = HashSet::with_capacity(ALL_DIGITS.len());

        // when
        for element in ALL_DIGITS {
            unique_elements.insert(*element);
        }

        // then
        assert_eq!(unique_elements.len(), ALL_DIGITS.len());
    }

    #[test]
    fn all_letters_contains_26_elements() {
        assert_eq!(ALL_LETTERS.len(), 26);
    }

    #[test]
    fn all_letters_contains_only_uppercase_chars_from_a_to_z() {
        for element in ALL_LETTERS {
            assert!(*element >= "A");
            assert!(*element <= "Z");
        }
    }

    #[test]
    fn all_letters_only_contains_unique_elements() {
        // given
        let mut unique_elements: HashSet<&str> = HashSet::with_capacity(ALL_LETTERS.len());

        // when
        for element in ALL_LETTERS {
            unique_elements.insert(*element);
        }

        // then
        assert_eq!(unique_elements.len(), ALL_LETTERS.len());
    }

    #[test]
    fn all_digits_all_letters_contains_36_elements() {
        assert_eq!(ALL_DIGITS_ALL_LETTERS.len(), 36);
    }

    #[test]
    fn all_digits_all_letters_contains_only_digits_and_uppercase_chars_from_a_to_z() {
        for element in ALL_DIGITS_ALL_LETTERS {
            assert!(*element >= "0");
            assert!(*element <= "Z");
            assert!(*element <= "9" || *element >= "A");
        }
    }

    #[test]
    fn all_digits_all_letters_only_contains_unique_elements() {
        // given
        let mut unique_elements: HashSet<&str> =
            HashSet::with_capacity(ALL_DIGITS_ALL_LETTERS.len());

        // when
        for element in ALL_DIGITS_ALL_LETTERS {
            unique_elements.insert(*element);
        }

        // then
        assert_eq!(unique_elements.len(), ALL_DIGITS_ALL_LETTERS.len());
    }

    #[test]
    fn random_element_returns_element_of_vec_when_called_with_nonempty_vec() {
        // given
        let input = ALL_DIGITS;

        // when
        let result = random_element(input).unwrap();

        // then
        assert!(input.contains(&result));
    }

    #[test]
    fn random_element_returns_err_when_input_is_empty() {
        // given
        let input: Vec<u8> = Vec::new();
        let expected_err_msg = "Cannot choose an element from an empty vector";

        // when
        let result = random_element(&input);

        // then
        assert!(result.is_err());
        assert_eq!(result, Err(expected_err_msg.to_owned()));
    }

    #[test]
    fn random_in_range_returns_at_least_lower_bound_when_called() {
        // given
        let lower: usize = 12;
        let upper: usize = 42;

        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let result = random_in_range(lower, upper);

            // then
            assert!(result.is_ok());
            assert!(result.unwrap() >= lower);
        }
    }

    #[test]
    fn random_in_range_returns_at_most_upper_bound_minus_1_when_called() {
        // given
        let lower: usize = 12;
        let upper: usize = 42;

        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let result = random_in_range(lower, upper);

            // then
            assert!(result.is_ok());
            assert!(result.unwrap() < upper);
        }
    }

    #[test]
    fn random_in_range_returns_different_numbers_when_called_multiple_times() {
        // given
        let lower: usize = 0;
        let upper: usize = 1_000_000_000;
        let loop_count = LOOP_COUNT_RND_TEST;
        let expected_min_different_results = loop_count as f32 * 0.99;
        let mut results: HashSet<usize> = HashSet::with_capacity(loop_count);

        // when
        for _ in 0..loop_count {
            let result = random_in_range(lower, upper);
            results.insert(result.unwrap());
        }

        // then
        assert!(results.len() as f32 > expected_min_different_results);
    }

    #[test]
    #[should_panic(expected = "range must be non-empty")]
    fn random_in_range_panics_when_range_is_empty_due_to_equal_input() {
        // given
        let input = 42;

        // when / then
        _ = random_in_range(input, input);
    }

    #[test]
    #[should_panic(expected = "range must be non-empty")]
    fn random_in_range_panics_when_range_is_empty_due_to_upper_bound_being_smaller() {
        // given
        let lower = 42;
        let faulty_upper = lower - 1;

        // when / then
        _ = random_in_range(lower, faulty_upper);
    }
}
