use crate::iban::iban_util::random_simple_iban;
use crate::util::country_info::CountryInformation;
use crate::util::generator_util::generate_multiple;
use crate::util::random_util::{ALL_DIGITS, ALL_DIGITS_ALL_LETTERS, ALL_LETTERS};
#[cfg(test)]
use strum_macros::EnumIter;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(js_name = IBAN_COUNTRY)]
#[cfg_attr(test, derive(EnumIter))]
pub enum IbanCountry {
    ANDORRA,
    AUSTRIA,
    CROATIA,
    CYPRUS,
    GERMANY,
    GREECE,
    ICELAND,
    IRELAND,
    LATVIA,
}

pub fn generate_random_iban(country: &IbanCountry) -> Result<String, String> {
    iban_fn_for_country(country)()
}

pub fn generate_random_iban_multiple(
    country: &IbanCountry,
    amount: i32,
) -> Result<Vec<String>, String> {
    // TODO: write tests
    let gen_fn = iban_fn_for_country(country);
    generate_multiple(&gen_fn, amount)
}

fn iban_fn_for_country(country: &IbanCountry) -> fn() -> Result<String, String> {
    // TODO: write tests
    match country {
        IbanCountry::ANDORRA => random_iban_andorra,
        IbanCountry::AUSTRIA => random_iban_austria,
        IbanCountry::CROATIA => random_iban_croatia,
        IbanCountry::CYPRUS => random_iban_cyprus,
        IbanCountry::GERMANY => random_iban_germany,
        IbanCountry::GREECE => random_iban_greece,
        IbanCountry::ICELAND => random_iban_iceland,
        IbanCountry::IRELAND => random_iban_ireland,
        IbanCountry::LATVIA => random_iban_latvia,
    }
}

fn random_iban_andorra() -> Result<String, String> {
    // TODO: write tests
    random_simple_iban(
        CountryInformation::Andorra.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        8,
        ALL_DIGITS_ALL_LETTERS,
        12,
    )
}

fn random_iban_austria() -> Result<String, String> {
    // TODO: write tests
    random_simple_iban(
        CountryInformation::Austria.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        5,
        ALL_DIGITS,
        11,
    )
}

fn random_iban_croatia() -> Result<String, String> {
    // TODO: write tests
    random_simple_iban(
        CountryInformation::Croatia.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        7,
        ALL_DIGITS,
        10,
    )
}

fn random_iban_cyprus() -> Result<String, String> {
    // TODO: write tests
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
    // TODO: write tests
    random_simple_iban(
        CountryInformation::Greece.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        7,
        ALL_DIGITS_ALL_LETTERS,
        16,
    )
}

fn random_iban_iceland() -> Result<String, String> {
    // TODO: write tests
    random_simple_iban(
        CountryInformation::Iceland.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        4,
        ALL_DIGITS,
        18,
    )
}

fn random_iban_ireland() -> Result<String, String> {
    // TODO: write tests
    random_simple_iban(
        CountryInformation::Ireland.iso_3166_1_alpha_2(),
        ALL_LETTERS,
        4,
        ALL_DIGITS,
        14,
    )
}

fn random_iban_latvia() -> Result<String, String> {
    // TODO: write tests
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
    use std::collections::HashSet;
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
    fn generate_random_iban_has_correct_check_digits_for_every_input_country() {
        // TODO: implement
    }

    #[test]
    fn generate_random_iban_has_random_output_for_every_input_country() {
        // TODO: implement
    }

    #[test]
    fn generate_random_iban_returns_iban_with_correct_length_when_country_is_germany() {
        // TODO: implement
    }

    #[test]
    fn generate_random_iban_returns_iban_starting_with_de_when_country_is_germany() {
        // TODO: implement
    }

    #[test]
    fn generate_random_iban_matches_the_format_when_country_is_germany() {
        // TODO: implement
    }
}
