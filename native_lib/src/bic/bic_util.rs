use crate::util::random_util::{
    ALL_DIGITS_ALL_LETTERS, ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O,
    ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_X, ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS, ALL_LETTERS,
    push_random_chars, random_choice, random_choice_with_probability, random_element,
};

const BRANCH_CODE_HEAD_OFFICE: &str = "XXX";
const BRANCH_CODE_HEAD_OFFICE_EMPTY: &str = "";

pub fn random_bank_code() -> Result<String, String> {
    // TODO: write tests
    let mut bank_code = String::new();
    push_random_chars(&mut bank_code, ALL_LETTERS, 4)?;
    Ok(bank_code)
}

pub fn random_location_code() -> Result<String, String> {
    // TODO: write tests
    let first = random_element(ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS)?;
    let second = random_element(ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O)?;
    Ok(format!("{first}{second}"))
}

pub fn random_branch_code() -> Result<String, String> {
    // TODO: write tests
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
