use crate::iban::iban_gen::{generate_random_iban, generate_random_iban_multiple};
pub use iban::iban_gen::IbanCountry;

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
