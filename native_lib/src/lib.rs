#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

use crate::iban::iban_gen::{generate_random_iban, generate_random_iban_multiple};
pub use bic::bic_gen::{
    BicCountry, random_bic, random_bic_for_code, random_bic_for_code_multiple, random_bic_multiple,
};
pub use iban::iban_gen::IbanCountry;

mod bic;
mod iban;
#[cfg(test)]
mod test_util;
mod util;

/// Generates an IBAN (International Bank Account Number) for the given country code.
///
/// IBANs are generated such that they satisfy the official structure and contain valid checksums.
/// Apart from that, the data is generated randomly, and any overlap with real-world data is purely
/// coincidental.
///
/// # Error Results
///
/// Errors would only occur in case there are issues with the underlying random number generator.
/// In these cases, we don't just panic to give users of this lib the choice of what to do in case
/// of an error.
///
/// # Example
///
/// ```rust
/// use test_data_kit::{random_iban, IbanCountry};
///
/// let iban = random_iban(&IbanCountry::Iceland).unwrap();
/// let country_code: String = iban.chars().take(2).collect();
///
/// assert_eq!(iban.len(), 26);
/// assert_eq!(country_code, "IS");
/// ```
pub fn random_iban(country: &IbanCountry) -> Result<String, String> {
    // TODO: add integration tests for Rust lib
    generate_random_iban(country)
}

/// Generates the specified amount of random IBANs (International Bank Account Numbers) for the
/// given country code.
///
/// IBANs are generated such that they satisfy the official structure and contain valid checksums.
/// Apart from that, the data is generated randomly, and any overlap with real-world data is purely
/// coincidental.
///
/// # Error Results
///
/// The specified amount of IBANs is expected to be positive (i.e., `amount > 0`). If this is not
/// the case, an error result is returned.
///
/// Apart from that, the generator should not return errors. Additional errors would only occur in
/// case there are any issues with the underlying random number generator. In these cases, we don't
/// just panic to give users of this lib the choice of what to do in case of an error.
///
/// # Example
///
/// ```rust
/// use test_data_kit::{random_iban, IbanCountry, random_iban_multiple};
///
/// let amount = 20;
/// let iban_results = random_iban_multiple(&IbanCountry::Cyprus, amount).unwrap();
///
/// assert_eq!(iban_results.len(), amount as usize);
///
/// for iban in iban_results {
///     let country_code: String = iban.chars().take(2).collect();
///     assert_eq!(country_code, "CY");
/// }
/// ```
pub fn random_iban_multiple(country: &IbanCountry, amount: i32) -> Result<Vec<String>, String> {
    // TODO: add integration tests for Rust lib
    // TODO: change amount to u32 (requires non-negative check in wasm lib)
    generate_random_iban_multiple(country, amount)
}
