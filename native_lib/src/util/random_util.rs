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
pub const ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS: &[&str] = &[
    "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F", "G", "H", "I", "J", "K",
    "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z",
];
pub const ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O: &[&str] = &[
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F", "G", "H", "I",
    "J", "K", "L", "M", "N", "P", "Q", "R", "S", "T", "U", "V", "W", "X", "Y", "Z",
];
pub const ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_X: &[&str] = &[
    "0", "1", "2", "3", "4", "5", "6", "7", "8", "9", "A", "B", "C", "D", "E", "F", "G", "H", "I",
    "J", "K", "L", "M", "N", "O", "P", "Q", "R", "S", "T", "U", "V", "W", "Y", "Z",
];

pub fn push_random_chars(
    string_to_expand: &mut String,
    allowed_chars: &[&str],
    len: usize,
) -> Result<(), String> {
    for _ in 0..len {
        string_to_expand.push_str(random_element(allowed_chars)?);
    }
    Ok(())
}

pub fn random_element<T>(elements: &[T]) -> Result<&T, String> {
    if elements.is_empty() {
        return Err("Cannot choose an element from an empty vector".to_owned());
    }

    let pos = random_in_range(0, elements.len())?;

    elements
        .get(pos)
        .ok_or_else(|| "random position is out of bounds".to_owned())
}

pub fn random_choice_with_probability(probability: f64) -> Result<bool, String> {
    if probability < 0.0 || probability > 1.0 {
        return Err("Probability must be between 0.0 and 1.0".to_owned());
    }

    let mut bytes = [0u8; size_of::<u64>()];
    fill(&mut bytes).map_err(|err| err.to_string())?;

    let random = u64::from_ne_bytes(bytes);
    let normalized = (random as f64) / (u64::MAX as f64 + 1.0);

    Ok(normalized < probability)
}

pub fn random_choice() -> Result<bool, String> {
    random_choice_with_probability(0.5)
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
    use crate::test_util::random_test_util::{
        DEFAULT_MIN_UNIQUE_RATIO, LOOP_COUNT_RND_TEST, assert_random_result,
    };
    use crate::test_util::string_test_util::assert_string_contains_only;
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
    fn all_digits_except_0_1_and_all_letters_contains_34_elements() {
        assert_eq!(ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS.len(), 34);
    }

    #[test]
    fn all_digits_except_0_1_and_all_letters_only_digits_geq_2_and_uppercase_chars_from_a_to_z() {
        for element in ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS {
            assert!(*element >= "2");
            assert!(*element <= "Z");
            assert!(*element <= "9" || *element >= "A");
        }
    }

    #[test]
    fn all_digits_except_0_1_and_all_letters_only_contains_unique_elements() {
        // given
        let mut unique_elements: HashSet<&str> =
            HashSet::with_capacity(ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS.len());

        // when
        for element in ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS {
            unique_elements.insert(*element);
        }

        // then
        assert_eq!(
            unique_elements.len(),
            ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS.len()
        );
    }

    #[test]
    fn all_digits_and_all_letters_except_o_contains_35_elements() {
        assert_eq!(ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O.len(), 35);
    }

    #[test]
    fn all_digits_and_all_letters_except_o_only_digits_and_uppercase_chars_from_a_to_z_except_o() {
        for element in ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O {
            assert!(*element >= "0");
            assert!(*element <= "Z");
            assert!(*element <= "9" || *element >= "A");
            assert_ne!(*element, "O");
        }
    }

    #[test]
    fn all_digits_and_all_letters_except_o_only_contains_unique_elements() {
        // given
        let mut unique_elements: HashSet<&str> =
            HashSet::with_capacity(ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O.len());

        // when
        for element in ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O {
            unique_elements.insert(*element);
        }

        // then
        assert_eq!(
            unique_elements.len(),
            ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O.len()
        );
    }

    #[test]
    fn all_digits_and_all_letters_except_x_contains_35_elements() {
        assert_eq!(ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_X.len(), 35);
    }

    #[test]
    fn all_digits_and_all_letters_except_x_only_digits_and_uppercase_chars_from_a_to_z_except_x() {
        for element in ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_X {
            assert!(*element >= "0");
            assert!(*element <= "Z");
            assert!(*element <= "9" || *element >= "A");
            assert_ne!(*element, "X");
        }
    }

    #[test]
    fn all_digits_and_all_letters_except_x_only_contains_unique_elements() {
        // given
        let mut unique_elements: HashSet<&str> =
            HashSet::with_capacity(ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_X.len());

        // when
        for element in ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_X {
            unique_elements.insert(*element);
        }

        // then
        assert_eq!(
            unique_elements.len(),
            ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_X.len()
        );
    }

    #[test]
    fn push_random_chars_has_correct_output_length_when_called_with_empty_input_string() {
        // given
        let mut result = String::new();
        let allowed_chars = ALL_DIGITS_ALL_LETTERS;
        let length = 123;

        // when
        push_random_chars(&mut result, allowed_chars, length).unwrap();

        // then
        assert_eq!(result.len(), length);
    }

    #[test]
    fn push_random_chars_has_correct_output_length_when_called_with_non_empty_input_string() {
        // given
        let mut result = String::from("abcdef");
        let allowed_chars = ALL_DIGITS_ALL_LETTERS;
        let init_length = result.len();
        let added_length = 123;

        // when
        push_random_chars(&mut result, allowed_chars, added_length).unwrap();

        // then
        assert_eq!(result.len(), init_length + added_length);
    }

    #[test]
    fn push_random_chars_only_pushes_allowed_chars_when_called() {
        // given
        let allowed_chars = ALL_DIGITS;
        let length = 20;

        for _ in 0..LOOP_COUNT_RND_TEST {
            let mut result = String::new();

            // when
            push_random_chars(&mut result, allowed_chars, length).unwrap();

            // then
            assert_string_contains_only(&result, ALL_DIGITS);
        }
    }

    #[test]
    fn push_random_chars_selects_different_chars_when_called() {
        // given
        let mut result = String::new();
        let allowed_chars = ALL_DIGITS_ALL_LETTERS;
        let length = LOOP_COUNT_RND_TEST;
        let expected_min_unique_chars = (allowed_chars.len() as f64 * 0.85).round() as usize;

        // when
        push_random_chars(&mut result, allowed_chars, length).unwrap();

        // then
        let unique_chars: HashSet<char> = HashSet::from_iter(result.chars());
        assert!(unique_chars.len() >= expected_min_unique_chars);
    }

    #[test]
    fn push_random_chars_has_different_results_when_called_multiple_times() {
        // given
        let allowed_chars = ALL_DIGITS_ALL_LETTERS;
        let length = 20;
        let call_count = LOOP_COUNT_RND_TEST;
        let expected_min_unique_results = (call_count as f64 * 0.95).round() as usize;
        let mut results: HashSet<String> = HashSet::with_capacity(call_count);

        // when
        for _ in 0..call_count {
            let mut fn_result = String::new();
            push_random_chars(&mut fn_result, allowed_chars, length).unwrap();
            results.insert(fn_result);
        }

        // then
        assert!(results.len() >= expected_min_unique_results);
    }

    #[test]
    fn push_random_chars_does_not_change_existing_chars_of_input_when_called_with_non_empty_input()
    {
        // given
        let mut string_to_expand = String::from("abcdef");
        let init_string = string_to_expand.clone();
        let allowed_chars = ALL_DIGITS;
        let length = 20;

        // when
        push_random_chars(&mut string_to_expand, allowed_chars, length).unwrap();

        // then
        let str_after_push: String = init_string.chars().take(init_string.len()).collect();
        assert_eq!(str_after_push, init_string);
    }

    #[test]
    fn random_element_returns_element_of_vec_when_called_with_nonempty_vec() {
        // given
        let input = ALL_DIGITS;

        // when
        let result = random_element(input).unwrap();

        // then
        assert!(input.contains(result));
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
    fn random_choice_with_probability_always_returns_true_when_probability_is_one() {
        // given
        let always_true = 1.0;

        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let choice = random_choice_with_probability(always_true).unwrap();

            // then
            assert!(choice);
        }
    }

    #[test]
    fn random_choice_with_probability_always_returns_false_when_probability_is_zero() {
        // given
        let always_false = 0.0;

        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let choice = random_choice_with_probability(always_false).unwrap();

            // then
            assert!(!choice);
        }
    }

    #[test]
    fn random_choice_with_probability_returns_mixed_results_when_probability_is_50_50() {
        // given
        let probability = 0.5;
        let mut true_count: u32 = 0;

        let loop_count = LOOP_COUNT_RND_TEST;
        let min_expected_true = (loop_count as f64 * 0.3) as u32;
        let max_expected_true = (loop_count as f64 * 0.7) as u32;

        // when
        for _ in 0..loop_count {
            if random_choice_with_probability(probability).unwrap() {
                true_count += 1;
            }
        }

        // then
        assert!(
            true_count >= min_expected_true,
            "Expected at least {} true returns (got {})",
            min_expected_true,
            true_count
        );
        assert!(
            true_count <= max_expected_true,
            "Expected at most {} true returns (got {})",
            max_expected_true,
            true_count
        );
    }

    #[test]
    fn random_choice_with_probability_returns_err_when_probability_is_less_than_zero() {
        // given
        let invalid = 0.0 - f64::EPSILON;

        // when
        let result = random_choice_with_probability(invalid);

        // then
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            "Probability must be between 0.0 and 1.0"
        );
    }

    #[test]
    fn random_choice_with_probability_returns_err_when_probability_is_greater_than_one() {
        // given
        let invalid = 1.0 + f64::EPSILON;

        // when
        let result = random_choice_with_probability(invalid);

        // then
        assert!(result.is_err());
        assert_eq!(
            result.unwrap_err(),
            "Probability must be between 0.0 and 1.0"
        );
    }

    #[test]
    fn random_choice_returns_mixed_results_when_called() {
        // given
        let mut true_count: u32 = 0;

        let loop_count = LOOP_COUNT_RND_TEST;
        let min_expected_true = (loop_count as f64 * 0.3) as u32;
        let max_expected_true = (loop_count as f64 * 0.7) as u32;

        // when
        for _ in 0..loop_count {
            if random_choice().unwrap() {
                true_count += 1;
            }
        }

        // then
        assert!(
            true_count >= min_expected_true,
            "Expected at least {} true returns (got {})",
            min_expected_true,
            true_count
        );
        assert!(
            true_count <= max_expected_true,
            "Expected at most {} true returns (got {})",
            max_expected_true,
            true_count
        );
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

        // when / then
        assert_random_result(
            &(|| random_in_range(lower, upper)),
            DEFAULT_MIN_UNIQUE_RATIO,
        );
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
