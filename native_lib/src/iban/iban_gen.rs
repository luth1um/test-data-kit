use crate::iban::iban_util::random_simple_iban;
use crate::util::country_info::CountryInformation;
use crate::util::generator_util::generate_multiple;
use crate::util::random_util::{ALL_DIGITS, ALL_DIGITS_ALL_LETTERS, ALL_LETTERS};
#[cfg(test)]
use strum_macros::EnumIter;

/// Represents all countries for which IBAN generation is implemented.
#[cfg_attr(test, derive(EnumIter, Eq, Hash, PartialEq))]
pub enum IbanCountry {
    /// IBAN country input for Andorra.
    Andorra,
    /// IBAN country input for Austria.
    Austria,
    /// IBAN country input for Croatia.
    Croatia,
    /// IBAN country input for Cyprus.
    Cyprus,
    /// IBAN country input for Germany.
    Germany,
    /// IBAN country input for Greece.
    Greece,
    /// IBAN country input for Iceland.
    Iceland,
    /// IBAN country input for Ireland.
    Ireland,
    /// IBAN country input for Latvia.
    Latvia,
}

pub fn generate_random_iban(country: &IbanCountry) -> Result<String, String> {
    iban_fn_for_country(country)()
}

pub fn generate_random_iban_multiple(
    country: &IbanCountry,
    amount: i32,
) -> Result<Vec<String>, String> {
    let gen_fn = iban_fn_for_country(country);
    generate_multiple(&gen_fn, amount)
}

fn iban_fn_for_country(country: &IbanCountry) -> fn() -> Result<String, String> {
    match country {
        IbanCountry::Andorra => random_iban_andorra,
        IbanCountry::Austria => random_iban_austria,
        IbanCountry::Croatia => random_iban_croatia,
        IbanCountry::Cyprus => random_iban_cyprus,
        IbanCountry::Germany => random_iban_germany,
        IbanCountry::Greece => random_iban_greece,
        IbanCountry::Iceland => random_iban_iceland,
        IbanCountry::Ireland => random_iban_ireland,
        IbanCountry::Latvia => random_iban_latvia,
    }
}

fn random_iban_andorra() -> Result<String, String> {
    random_simple_iban(
        CountryInformation::Andorra.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        8,
        ALL_DIGITS_ALL_LETTERS,
        12,
    )
}

fn random_iban_austria() -> Result<String, String> {
    random_simple_iban(
        CountryInformation::Austria.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        5,
        ALL_DIGITS,
        11,
    )
}

fn random_iban_croatia() -> Result<String, String> {
    random_simple_iban(
        CountryInformation::Croatia.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        7,
        ALL_DIGITS,
        10,
    )
}

fn random_iban_cyprus() -> Result<String, String> {
    random_simple_iban(
        CountryInformation::Cyprus.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        8,
        ALL_DIGITS_ALL_LETTERS,
        16,
    )
}

fn random_iban_germany() -> Result<String, String> {
    random_simple_iban(
        CountryInformation::Germany.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        8,
        ALL_DIGITS,
        10,
    )
}

fn random_iban_greece() -> Result<String, String> {
    random_simple_iban(
        CountryInformation::Greece.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        7,
        ALL_DIGITS_ALL_LETTERS,
        16,
    )
}

fn random_iban_iceland() -> Result<String, String> {
    random_simple_iban(
        CountryInformation::Iceland.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        4,
        ALL_DIGITS,
        18,
    )
}

fn random_iban_ireland() -> Result<String, String> {
    random_simple_iban(
        CountryInformation::Ireland.iso_3166_1_alpha_2(),
        ALL_LETTERS,
        4,
        ALL_DIGITS,
        14,
    )
}

fn random_iban_latvia() -> Result<String, String> {
    random_simple_iban(
        CountryInformation::Latvia.iso_3166_1_alpha_2(),
        ALL_LETTERS,
        4,
        ALL_DIGITS_ALL_LETTERS,
        13,
    )
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::iban::iban_util::iban_checksum;
    use crate::test_util::random_test_util::LOOP_COUNT_RND_TEST;
    use crate::test_util::string_test_util::assert_string_contains_only;
    use std::collections::{HashMap, HashSet};
    use strum::IntoEnumIterator;

    #[test]
    fn generate_random_iban_has_different_country_code_for_every_input_country() {
        // given
        let country_count = IbanCountry::iter().count();

        // when
        let mut unique_country_codes: HashSet<String> = HashSet::new();
        for country in IbanCountry::iter() {
            let country_code: String = generate_random_iban(&country)
                .unwrap()
                .chars()
                .take(2)
                .collect();
            unique_country_codes.insert(country_code);
        }

        // then
        assert_eq!(unique_country_codes.len(), country_count);
    }

    #[test]
    fn generate_random_iban_has_correct_iban_check_digits_for_every_input_country() {
        for country in IbanCountry::iter() {
            // when
            let iban = generate_random_iban(&country).unwrap();

            // then
            let iso_code: String = iban.chars().take(2).collect();
            let check_digits: String = iban.chars().skip(2).take(2).collect();
            let bban = extract_bban(&iban);

            let expected_check_digits = iban_checksum(&iso_code, &bban).unwrap();
            assert_eq!(check_digits, expected_check_digits);
        }
    }

    #[test]
    fn generate_random_iban_has_random_output_for_every_input_country() {
        for country in IbanCountry::iter() {
            // when
            let iban1 = generate_random_iban(&country).unwrap();
            let iban2 = generate_random_iban(&country).unwrap();

            // then
            assert_ne!(iban1, iban2);
        }
    }

    #[test]
    fn generate_random_iban_has_correct_country_code_for_every_input_country() {
        for country in IbanCountry::iter() {
            // when
            let iban = generate_random_iban(&country).unwrap();

            // then
            assert_iban_country_code(&country, &iban);
        }
    }

    #[test]
    fn generate_random_iban_returns_iban_with_correct_length_for_every_input_country() {
        // given
        let expected_lengths = HashMap::from([
            (IbanCountry::Andorra, 24),
            (IbanCountry::Austria, 20),
            (IbanCountry::Croatia, 21),
            (IbanCountry::Cyprus, 28),
            (IbanCountry::Germany, 22),
            (IbanCountry::Greece, 27),
            (IbanCountry::Iceland, 26),
            (IbanCountry::Ireland, 22),
            (IbanCountry::Latvia, 21),
        ]);

        for country in IbanCountry::iter() {
            let expected_length = expected_lengths.get(&country).unwrap();

            // when
            let length = generate_random_iban(&country).unwrap().len();

            // then
            assert_eq!(length, *expected_length);
        }
    }

    #[test]
    fn generate_random_iban_multiple_generates_specified_amount_when_called() {
        // given
        let amount = 23;

        // when
        let result = generate_random_iban_multiple(&IbanCountry::Iceland, amount).unwrap();

        // then
        assert_eq!(result.len(), amount as usize);
    }

    #[test]
    fn generate_random_iban_multiple_has_correct_country_code_for_every_input_country() {
        for country in IbanCountry::iter() {
            // when
            let ibans = generate_random_iban_multiple(&country, 1).unwrap();

            // then
            let first_iban = ibans.first().unwrap();
            assert_iban_country_code(&country, &first_iban.clone());
        }
    }

    #[test]
    fn generate_random_iban_matches_the_bban_format_when_country_is_andorra() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // given
            let country = IbanCountry::Andorra;

            // when
            let iban = generate_random_iban(&country).unwrap();

            // then
            assert_iban_matches_simple_bban_format(&iban, ALL_DIGITS, 8, ALL_DIGITS_ALL_LETTERS);
        }
    }

    #[test]
    fn generate_random_iban_matches_the_bban_format_when_country_is_austria() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // given
            let country = IbanCountry::Austria;

            // when
            let iban = generate_random_iban(&country).unwrap();

            // then
            assert_iban_matches_simple_bban_format(&iban, ALL_DIGITS, 5, ALL_DIGITS);
        }
    }

    #[test]
    fn generate_random_iban_matches_the_bban_format_when_country_is_croatia() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // given
            let country = IbanCountry::Croatia;

            // when
            let iban = generate_random_iban(&country).unwrap();

            // then
            assert_iban_matches_simple_bban_format(&iban, ALL_DIGITS, 7, ALL_DIGITS);
        }
    }

    #[test]
    fn generate_random_iban_matches_the_bban_format_when_country_is_cyprus() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // given
            let country = IbanCountry::Cyprus;

            // when
            let iban = generate_random_iban(&country).unwrap();

            // then
            assert_iban_matches_simple_bban_format(&iban, ALL_DIGITS, 8, ALL_DIGITS_ALL_LETTERS);
        }
    }

    #[test]
    fn generate_random_iban_matches_the_bban_format_when_country_is_germany() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // given
            let country = IbanCountry::Germany;

            // when
            let iban = generate_random_iban(&country).unwrap();

            // then
            assert_iban_matches_simple_bban_format(&iban, ALL_DIGITS, 8, ALL_DIGITS);
        }
    }

    #[test]
    fn generate_random_iban_matches_the_bban_format_when_country_is_greece() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // given
            let country = IbanCountry::Greece;

            // when
            let iban = generate_random_iban(&country).unwrap();

            // then
            assert_iban_matches_simple_bban_format(&iban, ALL_DIGITS, 7, ALL_DIGITS_ALL_LETTERS);
        }
    }

    #[test]
    fn generate_random_iban_matches_the_bban_format_when_country_is_iceland() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // given
            let country = IbanCountry::Iceland;

            // when
            let iban = generate_random_iban(&country).unwrap();

            // then
            assert_iban_matches_simple_bban_format(&iban, ALL_DIGITS, 4, ALL_DIGITS);
        }
    }

    #[test]
    fn generate_random_iban_matches_the_bban_format_when_country_is_ireland() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // given
            let country = IbanCountry::Ireland;

            // when
            let iban = generate_random_iban(&country).unwrap();

            // then
            assert_iban_matches_simple_bban_format(&iban, ALL_LETTERS, 4, ALL_DIGITS);
        }
    }

    #[test]
    fn generate_random_iban_matches_the_bban_format_when_country_is_latvia() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // given
            let country = IbanCountry::Latvia;

            // when
            let iban = generate_random_iban(&country).unwrap();

            // then
            assert_iban_matches_simple_bban_format(&iban, ALL_LETTERS, 4, ALL_DIGITS_ALL_LETTERS);
        }
    }

    fn assert_iban_country_code(country: &IbanCountry, iban: &str) {
        // given
        let expected_country_codes = HashMap::from([
            (IbanCountry::Andorra, "AD"),
            (IbanCountry::Austria, "AT"),
            (IbanCountry::Croatia, "HR"),
            (IbanCountry::Cyprus, "CY"),
            (IbanCountry::Germany, "DE"),
            (IbanCountry::Greece, "GR"),
            (IbanCountry::Iceland, "IS"),
            (IbanCountry::Ireland, "IE"),
            (IbanCountry::Latvia, "LV"),
        ]);
        let expected_country_code = expected_country_codes.get(country).unwrap();

        // when
        let country_code: String = iban.chars().take(2).collect();

        // then
        assert_eq!(country_code, *expected_country_code);
    }

    fn assert_iban_matches_simple_bban_format(
        iban: &str,
        bank_code_allowed: &[&str],
        bank_code_len: usize,
        account_number_allowed: &[&str],
    ) {
        let bban = extract_bban(iban);

        let bank_code: String = bban.chars().take(bank_code_len).collect();
        assert_string_contains_only(&bank_code, bank_code_allowed);

        let account_number: String = bban.chars().skip(bank_code_len).collect();
        assert_string_contains_only(&account_number, account_number_allowed);
    }

    fn extract_bban(iban: &str) -> String {
        iban.chars().skip(4).collect()
    }
}
