mod iban;
#[cfg(test)]
mod test_util;
mod util;

pub use iban::iban_gen::IbanCountry;

use crate::iban::iban_gen::{generate_random_iban, generate_random_iban_multiple};
use wasm_bindgen::prelude::wasm_bindgen;

/// Generates a random IBAN satisfying checksum constraints for the specified country.
///
/// @param country the country for which the IBAN will be generated
/// @returns a random IBAN for the specified country
/// @throws {Error} if the generator encounters an unexpected internal issue
///
/// @example
/// const iban = randomIban(IBAN_COUNTRY.GERMANY);
/// console.log(iban); // e.g., 'DE41576764994824777093'
#[wasm_bindgen(js_name = randomIban)]
pub fn random_iban(country: IbanCountry) -> String {
    // TODO: add integration test for Rust lib
    match generate_random_iban(&country) {
        Ok(iban) => iban,
        Err(msg) => wasm_bindgen::throw_str(&msg),
    }
}

#[wasm_bindgen(js_name = randomIbanMultiple)]
pub fn random_iban_multiple(country: IbanCountry, amount: i32) -> Vec<String> {
    // TODO: add integration test for Rust lib
    match generate_random_iban_multiple(&country, amount) {
        Ok(iban) => iban,
        Err(msg) => wasm_bindgen::throw_str(&msg),
    }
}
