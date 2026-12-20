#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

use crate::bic::bic_gen::{
    generate_random_bic, generate_random_bic_for_code, generate_random_bic_for_code_multiple,
    generate_random_bic_multiple, validate_bic_country_code,
};
use crate::iban::iban_gen::{generate_random_iban, generate_random_iban_multiple};
pub use bic::bic_gen::BicCountry;
pub use iban::iban_gen::IbanCountry;

mod bic;
mod iban;
#[cfg(test)]
mod test_util;
mod util;

/// Generates a random BIC (Business Identifier Code) for the given country.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate a BIC for a country that is not available in the [`BicCountry`] enum,
/// you can use [`random_bic_for_code`]. However, if the country is available as part of the enum,
/// we recommend using the enum to avoid typos.
///
/// # Error Results
///
/// Normally, the generator should not return errors. Errors would only occur in case there are any
/// issues with the underlying random number generator. In these cases, we don't just panic to give
/// users of this lib the choice of what to do in case of an error.
///
/// # Example
///
/// ```rust
/// use test_data_kit::{random_bic, BicCountry};
///
/// let bic = random_bic(&BicCountry::Germany).unwrap();
///
/// let length_8_or_11 = bic.len() == 8 || bic.len() == 11;
/// assert!(length_8_or_11);
///
/// let country_code: String = bic.chars().skip(4).take(2).collect();
/// assert_eq!(country_code, "DE");
/// ```
pub fn random_bic(country: &BicCountry) -> Result<String, String> {
    // TODO: add integration tests for Rust lib
    generate_random_bic(country)
}

/// Generates the specified amount of BICs (Business Identifier Codes) for the given country.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate BICs for a country that is not available in the [`BicCountry`] enum,
/// you can use [`random_bic_for_code_multiple`]. However, if the country is available as part of
/// the enum, we recommend using the enum to avoid typos.
///
/// # Error Results
///
/// The specified amount of BICs is expected to be positive (i.e., `amount > 0`). If this is not the
/// case, an error result is returned.
///
/// Apart from that, the generator should not return errors. Additional errors would only occur in
/// case there are any issues with the underlying random number generator. In these cases, we don't
/// just panic to give users of this lib the choice of what to do in case of an error.
///
/// # Example
///
/// ```rust
/// use test_data_kit::{random_bic, BicCountry, random_bic_multiple};
///
/// let codes = random_bic_multiple(&BicCountry::France, 10).unwrap();
///
/// assert_eq!(codes.len(), 10);
///
/// for bic in codes {
///     let country_code: String = bic.chars().skip(4).take(2).collect();
///     assert_eq!(country_code, "FR");
/// }
/// ```
pub fn random_bic_multiple(country: &BicCountry, amount: i32) -> Result<Vec<String>, String> {
    // TODO: add integration tests for Rust lib
    // TODO: change amount to u32
    generate_random_bic_multiple(country, amount)
}

/// Generates a random BIC (Business Identifier Code) for the given country code.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate a BIC for a country that is available in the [`BicCountry`] enum, you
/// should use [`random_bic`] instead to avoid typos.
///
/// # Error Results
///
/// The country code is expected to be an upper-case ASCII two-letter input. If this is not the
/// case, an error result is returned.
///
/// Apart from that, the generator should not return errors. Additional errors would only occur in
/// case there are any issues with the underlying random number generator. In these cases, we don't
/// just panic to give users of this lib the choice of what to do in case of an error.
///
/// # Example
///
/// ```rust
/// use test_data_kit::{random_bic_for_code, BicCountry};
///
/// let country_code = "AB";
/// let bic_result = random_bic_for_code(country_code);
/// assert!(bic_result.is_ok());
/// let bic = bic_result.unwrap();
///
/// let length_8_or_11 = bic.len() == 8 || bic.len() == 11;
/// assert!(length_8_or_11);
///
/// let country_code: String = bic.chars().skip(4).take(2).collect();
/// assert_eq!(country_code, country_code);
///
/// let invalid = random_bic_for_code("C");
/// assert!(invalid.is_err());
/// ```
pub fn random_bic_for_code(country_code: &str) -> Result<String, String> {
    // TODO: add integration tests for Rust lib
    validate_bic_country_code(country_code)?;
    generate_random_bic_for_code(country_code)
}

/// Generates the specified amound of random BICs (Business Identifier Codes) for the given country
/// code.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate a BIC for a country that is available in the [`BicCountry`] enum, you
/// should use [`random_bic_multiple`] instead to avoid typos.
///
/// # Error Results
///
/// The country code is expected to be an upper-case ASCII two-letter input. If this is not the
/// case, an error result is returned. Additionally, the specified amount of BICs is expected to be
/// positive (i.e., `amount > 0`). If this is not the case, an error result is returned.
///
/// Apart from that, the generator should not return errors. Additional errors would only occur in
/// case there are any issues with the underlying random number generator. In these cases, we don't
/// just panic to give users of this lib the choice of what to do in case of an error.
///
/// # Example
///
/// ```rust
/// use test_data_kit::{random_bic_for_code_multiple, BicCountry};
///
/// let country_code = "EF";
/// let amount = 7;
/// let bic_results = random_bic_for_code_multiple(country_code, amount).unwrap();
///
/// assert_eq!(bic_results.len(), amount as usize);
///
/// for bic in bic_results {
///     let country_code: String = bic.chars().skip(4).take(2).collect();
///     assert_eq!(country_code, country_code);
/// }
///
/// let invalid = random_bic_for_code_multiple("A1", amount);
/// assert!(invalid.is_err());
/// ```
pub fn random_bic_for_code_multiple(
    country_code: &str,
    amount: i32,
) -> Result<Vec<String>, String> {
    // TODO: add integration tests for Rust lib
    // TODO: change amount to u32
    validate_bic_country_code(country_code)?;
    generate_random_bic_for_code_multiple(country_code, amount)
}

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
    // TODO: change amount to u32
    generate_random_iban_multiple(country, amount)
}
