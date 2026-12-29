mod util;

use test_data_kit::{random_iban, random_iban_multiple};

pub use crate::util::iban_util::JsIbanCountry; // TODO: Do I need this to be pub or at all?
use wasm_bindgen::prelude::wasm_bindgen;

/// Generates a random IBAN satisfying checksum constraints for the specified country.
///
/// @param country the country for which the IBAN will be generated
/// @returns a random IBAN for the specified country
/// @throws {Error} if the generator encounters an unexpected internal issue
///
/// @example
/// const iban = randomIban(IbanCountry.GERMANY);
/// console.log(iban); // e.g., 'DE41576764994824777093'
#[wasm_bindgen(js_name = randomIban)]
pub fn random_iban_wasm(country: JsIbanCountry) -> String {
    // TODO: move to iban_util?
    // TODO: update docs to match style of docs for BIC generators
    // TODO: update function signature to match BIC generators (Result<String, JsError>)
    match random_iban(&country.to_tdk_iban_country()) {
        Ok(iban) => iban,
        Err(msg) => wasm_bindgen::throw_str(&msg),
    }
}

/// Generates an array of random IBANs satisfying checksum constraints for the specified country.
///
/// @param country the country for which the IBANs will be generated
/// @param amount the amount of IBANs that will be generated
/// @returns an array of random IBANs for the specified country
/// @throws {Error} if `amount` is non-positive or the generator encounters an unexpected internal issue
///
/// @example
/// const iban = randomIbanMultiple(IbanCountry.GERMANY, 2);
/// console.log(iban); // e.g., ['DE41576764994824777093','DE08941079280613511981']
#[wasm_bindgen(js_name = randomIbanMultiple)]
pub fn random_iban_multiple_wasm(country: JsIbanCountry, amount: i32) -> Vec<String> {
    // TODO: move to iban_util?
    // TODO: update docs to match style of docs for BIC generators
    // TODO: update function signature to match BIC generators (Result<Vec<String>, JsError>)
    match random_iban_multiple(&country.to_tdk_iban_country(), amount) {
        Ok(iban) => iban,
        Err(msg) => wasm_bindgen::throw_str(&msg),
    }
}
