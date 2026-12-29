use crate::util::random_util::{
    ALL_DIGITS_ALL_LETTERS, ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O,
    ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_X, ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS, ALL_LETTERS,
    push_random_chars, random_choice, random_choice_with_probability, random_element,
};

const BRANCH_CODE_HEAD_OFFICE: &str = "XXX";
const BRANCH_CODE_HEAD_OFFICE_EMPTY: &str = "";

pub fn random_bank_code() -> Result<String, String> {
    let mut bank_code = String::new();
    push_random_chars(&mut bank_code, ALL_LETTERS, 4)?;
    Ok(bank_code)
}

pub fn random_location_code() -> Result<String, String> {
    let first = random_element(ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS)?;
    let second = random_element(ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O)?;
    Ok(format!("{first}{second}"))
}

pub fn random_branch_code() -> Result<String, String> {
    // 10% chance to return code for head office (either "XXX" or empty)
    if random_choice_with_probability(0.1)? {
        return if random_choice()? {
            Ok(BRANCH_CODE_HEAD_OFFICE.to_owned())
        } else {
            Ok(BRANCH_CODE_HEAD_OFFICE_EMPTY.to_owned())
        };
    }

    let first = random_element(ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_X)?;
    let second = random_element(ALL_DIGITS_ALL_LETTERS)?;
    let third = random_element(ALL_DIGITS_ALL_LETTERS)?;
    Ok(format!("{first}{second}{third}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::random_test_util::{
        DEFAULT_MIN_UNIQUE_RATIO, LOOP_COUNT_RND_TEST, assert_random_result,
    };
    use crate::test_util::string_test_util::assert_string_contains_only;
    use std::iter::repeat_with;

    #[test]
    fn random_bank_code_returns_random_result_when_called() {
        assert_random_result(&(|| random_bank_code()), DEFAULT_MIN_UNIQUE_RATIO);
    }

    #[test]
    fn random_bank_code_has_length_4_when_called() {
        // when
        let bank_code = random_bank_code().unwrap();

        // then
        assert_eq!(bank_code.len(), 4);
    }

    #[test]
    fn random_bank_code_returns_only_uppercase_ascii_letters_when_called() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let bank_code = random_bank_code().unwrap();

            // then
            assert_string_contains_only(&bank_code, ALL_LETTERS);
        }
    }

    #[test]
    fn random_location_code_returns_random_result_when_called() {
        assert_random_result(&(|| random_location_code()), 0.4);
    }

    #[test]
    fn random_location_code_has_length_2_when_called() {
        // when
        let location_code = random_location_code().unwrap();

        // then
        assert_eq!(location_code.len(), 2);
    }

    #[test]
    fn random_location_code_returns_only_letters_and_digits_except_0_1_for_first_char_when_called()
    {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let location_code = random_location_code().unwrap();
            let first = location_code.chars().next().unwrap().to_string();

            // then
            assert_string_contains_only(&first, ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS);
        }
    }

    #[test]
    fn random_location_code_returns_only_digits_and_letters_except_o_for_second_char_when_called() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let location_code = random_location_code().unwrap();
            let second = location_code.chars().nth(1).unwrap().to_string();

            // then
            assert_string_contains_only(&second, ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O);
        }
    }

    #[test]
    fn random_branch_code_returns_random_result_when_called() {
        assert_random_result(&(|| random_branch_code()), 0.7);
    }

    #[test]
    fn random_branch_code_sometimes_returns_length_0_when_called() {
        // given
        let mut zero_count = 0;

        // when
        for _ in 0..LOOP_COUNT_RND_TEST {
            if random_branch_code().unwrap().is_empty() {
                zero_count += 1;
            }
        }

        // then
        assert!(zero_count > 0);
    }

    #[test]
    fn random_branch_code_sometimes_returns_length_3_when_called() {
        // given
        let mut three_count = 0;

        // when
        for _ in 0..LOOP_COUNT_RND_TEST {
            if random_branch_code().unwrap().len() == 3 {
                three_count += 1;
            }
        }

        // then
        assert!(three_count > 0);
    }

    #[test]
    fn random_branch_code_only_returns_length_0_or_3_when_called() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let branch_code = random_branch_code().unwrap();

            // then
            let has_length_0_or_3 = branch_code.is_empty() || branch_code.len() == 3;
            assert!(
                has_length_0_or_3,
                "Expected branch code to have length 0 or 3 (found '{}')",
                branch_code
            );
        }
    }

    #[test]
    fn random_branch_code_sometimes_returns_xxx_when_called() {
        // given
        let mut xxx_count = 0;

        // when
        for _ in 0..LOOP_COUNT_RND_TEST {
            if random_branch_code().unwrap() == BRANCH_CODE_HEAD_OFFICE {
                xxx_count += 1;
            }
        }

        // then
        assert!(xxx_count > 0);
    }

    #[test]
    fn random_branch_code_only_starts_with_x_when_result_is_xxx() {
        // when
        let x_starts: Vec<String> = repeat_with(|| random_branch_code().unwrap())
            .take(LOOP_COUNT_RND_TEST)
            .filter(|bc| bc.starts_with("X"))
            .collect();

        // then
        assert!(!x_starts.is_empty());

        for branch_code in x_starts {
            assert_eq!(branch_code, "XXX");
        }
    }

    #[test]
    fn random_branch_code_only_consists_of_digits_and_ascii_letters_when_called() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let branch_code = random_branch_code().unwrap();

            // then
            assert_string_contains_only(&branch_code, ALL_DIGITS_ALL_LETTERS);
        }
    }
}
