pub fn assert_string_contains_only(str_to_check: &str, allowed_chars: &[&str]) -> () {
    for element in str_to_check.chars() {
        let allowed = allowed_chars.contains(&element.to_string().as_str());
        assert!(
            allowed,
            "string '{}' contains forbidden char '{}'",
            str_to_check, element
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::util::random_util::{ALL_DIGITS, ALL_LETTERS};

    #[test]
    fn assert_string_contains_only_does_nothing_when_all_chars_are_allowed() {
        // given
        let str_to_check = "ABC";
        let allowed_cars = ALL_LETTERS;

        // when / then
        assert_string_contains_only(str_to_check, allowed_cars);
    }

    #[test]
    #[should_panic(expected = "string '123f' contains forbidden char 'f'")]
    fn assert_string_contains_only_panics_when_one_char_is_forbidden() {
        // given
        let str_to_check = "123f";
        let allowed_cars = ALL_DIGITS;

        // when / then
        assert_string_contains_only(str_to_check, allowed_cars);
    }
}
