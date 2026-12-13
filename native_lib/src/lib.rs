use crate::bic::bic_gen::{
    BicCountry, generate_random_bic, generate_random_bic_for_country,
    generate_random_bic_for_country_multiple, generate_random_bic_multiple,
};
use crate::iban::iban_gen::{generate_random_iban, generate_random_iban_multiple};
pub use iban::iban_gen::IbanCountry;

mod bic;
mod iban;
#[cfg(test)]
mod test_util;
mod util;

pub fn random_iban(country: &IbanCountry) -> Result<String, String> {
    // TODO: add integration test for Rust lib
    // TODO: add doc comment
    generate_random_iban(country)
}

pub fn random_iban_multiple(country: &IbanCountry, amount: i32) -> Result<Vec<String>, String> {
    // TODO: add integration test for Rust lib
    // TODO: add doc comment
    generate_random_iban_multiple(country, amount)
}

pub fn random_bic_for_country(country_code: &str) -> Result<String, String> {
    // TODO: add integration test for Rust lib
    // TODO: add doc comment
    generate_random_bic_for_country(country_code)
}

pub fn random_bic_for_country_multiple(
    country_code: &str,
    amount: i32,
) -> Result<Vec<String>, String> {
    // TODO: add integration test for Rust lib
    // TODO: add doc comment
    generate_random_bic_for_country_multiple(country_code, amount)
}

pub fn random_bic(country: &BicCountry) -> Result<String, String> {
    // TODO: add integration test for Rust lib
    // TODO: add doc comment
    generate_random_bic(country)
}

pub fn random_bic_multiple(country: &BicCountry, amount: i32) -> Result<Vec<String>, String> {
    // TODO: add integration test for Rust lib
    // TODO: add doc comment
    generate_random_bic_multiple(country, amount)
}
