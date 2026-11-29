use crate::iban::iban_util::random_simple_iban;
use crate::util::country_info::CountryInformation;
use crate::util::generator_util::generate_multiple;
use crate::util::random_util::{ALL_DIGITS, ALL_DIGITS_ALL_LETTERS, ALL_LETTERS};
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(js_name = IBAN_COUNTRY)]
pub enum IbanCountry {
    GERMANY,
    ICELAND,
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
    match country {
        IbanCountry::GERMANY => random_iban_germany,
        IbanCountry::ICELAND => random_iban_iceland,
        IbanCountry::LATVIA => random_iban_latvia,
    }
}

fn random_iban_germany() -> Result<String, String> {
    // TODO: write tests
    random_simple_iban(
        CountryInformation::Germany.iso_3166_1_alpha_2(),
        ALL_DIGITS,
        8,
        ALL_DIGITS,
        10,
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
