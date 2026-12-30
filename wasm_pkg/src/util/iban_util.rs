use crate::util::wasm_number_util::map_to_unsigned;
#[cfg(test)]
use strum_macros::EnumIter;
use test_data_kit::{IbanCountry, random_iban, random_iban_multiple};
use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(js_name = IbanCountry)]
#[cfg_attr(test, derive(EnumIter, Debug, PartialEq))]
#[allow(non_camel_case_types)] // use UPPER_CASE as this is exported to JavaScript
#[allow(clippy::upper_case_acronyms)] // use UPPER_CASE as this is exported to JavaScript
pub enum JsIbanCountry {
    ANDORRA,
    AUSTRIA,
    CROATIA,
    CYPRUS,
    GERMANY,
    GREECE,
    ICELAND,
    IRELAND,
    LATVIA,
    LIECHTENSTEIN,
    LITHUANIA,
    LUXEMBOURG,
    MOLDOVA,
    ROMANIA,
    RUSSIA,
    SWITZERLAND,
    VATICAN_CITY,
}

/// Generates a random IBAN satisfying checksum constraints for the specified country.
///
/// @example
/// const iban = randomIban(IbanCountry.GERMANY);
/// console.log(iban); // e.g., 'DE41576764994824777093'
///
/// @throws {Error} if the generator encounters an unexpected internal issue
#[wasm_bindgen(js_name = randomIban, return_description = "a random IBAN for the specified country")]
pub fn random_iban_wasm(
    #[wasm_bindgen(param_description = "the country for which the IBAN will be generated")] country: JsIbanCountry,
) -> Result<String, JsError> {
    random_iban(&country.to_tdk_iban_country()).map_err(|e: String| JsError::new(&e))
}

/// Generates an array of random IBANs satisfying checksum constraints for the specified country.
///
/// @example
/// const iban = randomIbanMultiple(IbanCountry.GERMANY, 2);
/// console.log(iban); // e.g., ['DE41576764994824777093','DE08941079280613511981']
///
/// @throws {Error} if `amount` is non-positive or the generator encounters an unexpected internal issue
#[wasm_bindgen(js_name = randomIbanMultiple, return_description = "an array of random IBANs for the specified country")]
pub fn random_iban_multiple_wasm(
    #[wasm_bindgen(param_description = "the country for which the IBANs will be generated")]
    country: JsIbanCountry,
    #[wasm_bindgen(param_description = "the amount of IBANs that will be generated")] amount: i32,
) -> Result<Vec<String>, JsError> {
    let u_amount = map_to_unsigned(amount).map_err(|e: String| JsError::new(&e))?;
    random_iban_multiple(&country.to_tdk_iban_country(), u_amount)
        .map_err(|e: String| JsError::new(&e))
}

impl JsIbanCountry {
    fn to_tdk_iban_country(&self) -> IbanCountry {
        match self {
            Self::ANDORRA => IbanCountry::Andorra,
            Self::AUSTRIA => IbanCountry::Austria,
            Self::CROATIA => IbanCountry::Croatia,
            Self::CYPRUS => IbanCountry::Cyprus,
            Self::GERMANY => IbanCountry::Germany,
            Self::GREECE => IbanCountry::Greece,
            Self::ICELAND => IbanCountry::Iceland,
            Self::IRELAND => IbanCountry::Ireland,
            Self::LATVIA => IbanCountry::Latvia,
            Self::LIECHTENSTEIN => IbanCountry::Liechtenstein,
            Self::LITHUANIA => IbanCountry::Lithuania,
            Self::LUXEMBOURG => IbanCountry::Luxembourg,
            Self::MOLDOVA => IbanCountry::Moldova,
            Self::ROMANIA => IbanCountry::Romania,
            Self::RUSSIA => IbanCountry::Russia,
            Self::SWITZERLAND => IbanCountry::Switzerland,
            Self::VATICAN_CITY => IbanCountry::VaticanCity,
        }
    }
}

#[cfg(test)]
fn tdk_iban_to_js_iban(country: &IbanCountry) -> JsIbanCountry {
    // The only purpose of this function is to produce compile errors when IbanCountry is expanded.
    // That way, a developer is reminded that this file also needs updates in case of a new IbanCountry.
    match country {
        IbanCountry::Andorra => JsIbanCountry::ANDORRA,
        IbanCountry::Austria => JsIbanCountry::AUSTRIA,
        IbanCountry::Croatia => JsIbanCountry::CROATIA,
        IbanCountry::Cyprus => JsIbanCountry::CYPRUS,
        IbanCountry::Germany => JsIbanCountry::GERMANY,
        IbanCountry::Greece => JsIbanCountry::GREECE,
        IbanCountry::Iceland => JsIbanCountry::ICELAND,
        IbanCountry::Ireland => JsIbanCountry::IRELAND,
        IbanCountry::Latvia => JsIbanCountry::LATVIA,
        IbanCountry::Liechtenstein => JsIbanCountry::LIECHTENSTEIN,
        IbanCountry::Lithuania => JsIbanCountry::LITHUANIA,
        IbanCountry::Luxembourg => JsIbanCountry::LUXEMBOURG,
        IbanCountry::Moldova => JsIbanCountry::MOLDOVA,
        IbanCountry::Romania => JsIbanCountry::ROMANIA,
        IbanCountry::Russia => JsIbanCountry::RUSSIA,
        IbanCountry::Switzerland => JsIbanCountry::SWITZERLAND,
        IbanCountry::VaticanCity => JsIbanCountry::VATICAN_CITY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strum::IntoEnumIterator;

    #[test]
    fn js_iban_country_contains_the_same_countries_as_tdk_iban_country() {
        for js_country in JsIbanCountry::iter() {
            // when
            let tdk_country = js_country.to_tdk_iban_country();
            let result_js_country = tdk_iban_to_js_iban(&tdk_country);

            // then
            assert_eq!(result_js_country, js_country);
        }
    }
}
