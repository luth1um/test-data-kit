use crate::util::wasm_number_util::map_to_unsigned;
#[cfg(test)]
use strum_macros::EnumIter;
use test_data_kit::{
    BicCountry, random_bic, random_bic_for_code, random_bic_for_code_multiple, random_bic_multiple,
};
use wasm_bindgen::JsError;
use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(js_name = BicCountry)]
#[cfg_attr(test, derive(EnumIter, Debug, PartialEq))]
#[allow(non_camel_case_types)] // use UPPER_CASE as this is exported to JavaScript
#[allow(clippy::upper_case_acronyms)] // use UPPER_CASE as this is exported to JavaScript
pub enum JsBicCountry {
    ANDORRA,
    AUSTRIA,
    BELGIUM,
    BULGARIA,
    CROATIA,
    CYPRUS,
    CZECH_REPUBLIC,
    DENMARK,
    ESTONIA,
    FINLAND,
    FRANCE,
    GERMANY,
    GREECE,
    HUNGARY,
    ICELAND,
    IRELAND,
    ITALY,
    LATVIA,
    LIECHTENSTEIN,
    LITHUANIA,
    LUXEMBOURG,
    MALTA,
    MOLDOVA,
    MONACO,
    NETHERLANDS,
    NORWAY,
    POLAND,
    PORTUGAL,
    ROMANIA,
    RUSSIA,
    SAN_MARINO,
    SLOVAKIA,
    SPAIN,
    SWEDEN,
    SWITZERLAND,
    UNITED_KINGDOM,
    VATICAN_CITY,
}

/// Generates a random BIC (Business Identifier Code) for the given country.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate a BIC for a country that is not available in the `BicCountry` enum, you
/// can use `randomBicForCode`. However, if the country is available as part of the enum, we
/// recommend using the enum to avoid typos.
///
/// @example
/// const bic = randomBic(BicCountry.NETHERLANDS);
/// console.log(bic); // e.g., 'WGUVNLE3R92'
///
/// @throws {Error} if the generator encounters an unexpected internal issue
#[wasm_bindgen(js_name = randomBic, return_description = "a random BIC for the specified country")]
pub fn random_bic_wasm(
    #[wasm_bindgen(param_description = "the country for which the BIC will be generated")] country: JsBicCountry,
) -> Result<String, JsError> {
    random_bic(&country.to_tdk_bic_country()).map_err(|e: String| JsError::new(&e))
}

/// Generates the specified amount of BICs (Business Identifier Codes) for the given country.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate BICs for a country that is not available in the `BicCountry` enum,
/// you can use `randomBicForCodeMultiple`. However, if the country is available as part of the
/// enum, we recommend using the enum to avoid typos.
///
/// @example
/// const bics = randomBicMultiple(BicCountry.NETHERLANDS, 2);
/// console.log(bics); // e.g., ['VKRONLEW1XT','RFGHNLKXUGP']
///
/// @throws {Error} if `amount` is non-positive or the generator encounters an unexpected internal issue
#[wasm_bindgen(js_name = randomBicMultiple, return_description = "an array of random BICs for the specified country")]
pub fn random_bic_multiple_wasm(
    #[wasm_bindgen(param_description = "the country for which the BICs will be generated")] country: JsBicCountry,
    #[wasm_bindgen(param_description = "amount of BICs that will be generated")] amount: i32,
) -> Result<Vec<String>, JsError> {
    let u_amount = map_to_unsigned(amount).map_err(|e: String| JsError::new(&e))?;
    random_bic_multiple(&country.to_tdk_bic_country(), u_amount)
        .map_err(|e: String| JsError::new(&e))
}

/// Generates a random BIC (Business Identifier Code) for the given country code.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate a BIC for a country that is available in the `BicCountry` enum, you
/// should use `randomBic` instead to avoid typos.
///
/// @example
/// const bic = randomBic("AB");
/// console.log(bic); // e.g., 'JVGQAB96CFC'
///
/// @throws {Error} if `countryCode` is not a two-letter upper-case ASCII input or the generator encounters an unexpected internal issue
#[wasm_bindgen(js_name = randomBicForCode, return_description = "a random BIC for the specified country code")]
pub fn random_bic_for_code_wasm(
    #[wasm_bindgen(js_name = countryCode, param_description = "the country code for which the BIC will be generated")]
    country_code: &str,
) -> Result<String, JsError> {
    random_bic_for_code(country_code).map_err(|e: String| JsError::new(&e))
}

/// Generates the specified amound of random BICs (Business Identifier Codes) for the given country
/// code.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate a BIC for a country that is available in the `BicCountry` enum, you
/// should use `randomBicMultiple` instead to avoid typos.
///
/// @example
/// const bics = randomBicMultiple("XY", 2);
/// console.log(bics); // e.g., ['NRIJXY9WWJI','XUDGXYX49OC']
///
/// @throws {Error} if `countryCode` is not a two-letter upper-case ASCII input, `amount` is non-positive, or the generator encounters an unexpected internal issue
#[wasm_bindgen(js_name = randomBicForCodeMultiple, return_description = "an array of random BICs for the specified country code")]
pub fn random_bic_for_code_multiple_wasm(
    #[wasm_bindgen(js_name = countryCode, param_description = "the country code for which the BICs will be generated")]
    country_code: &str,
    #[wasm_bindgen(param_description = "amount of BICs that will be generated")] amount: i32,
) -> Result<Vec<String>, JsError> {
    let u_amount = map_to_unsigned(amount).map_err(|e: String| JsError::new(&e))?;
    random_bic_for_code_multiple(country_code, u_amount).map_err(|e: String| JsError::new(&e))
}

impl JsBicCountry {
    fn to_tdk_bic_country(&self) -> BicCountry {
        match self {
            Self::ANDORRA => BicCountry::Andorra,
            Self::AUSTRIA => BicCountry::Austria,
            Self::BELGIUM => BicCountry::Belgium,
            Self::BULGARIA => BicCountry::Bulgaria,
            Self::CROATIA => BicCountry::Croatia,
            Self::CYPRUS => BicCountry::Cyprus,
            Self::CZECH_REPUBLIC => BicCountry::CzechRepublic,
            Self::DENMARK => BicCountry::Denmark,
            Self::ESTONIA => BicCountry::Estonia,
            Self::FINLAND => BicCountry::Finland,
            Self::FRANCE => BicCountry::France,
            Self::GERMANY => BicCountry::Germany,
            Self::GREECE => BicCountry::Greece,
            Self::HUNGARY => BicCountry::Hungary,
            Self::ICELAND => BicCountry::Iceland,
            Self::IRELAND => BicCountry::Ireland,
            Self::ITALY => BicCountry::Italy,
            Self::LATVIA => BicCountry::Latvia,
            Self::LIECHTENSTEIN => BicCountry::Liechtenstein,
            Self::LITHUANIA => BicCountry::Lithuania,
            Self::LUXEMBOURG => BicCountry::Luxembourg,
            Self::MALTA => BicCountry::Malta,
            Self::MOLDOVA => BicCountry::Moldova,
            Self::MONACO => BicCountry::Monaco,
            Self::NETHERLANDS => BicCountry::Netherlands,
            Self::NORWAY => BicCountry::Norway,
            Self::POLAND => BicCountry::Poland,
            Self::PORTUGAL => BicCountry::Portugal,
            Self::ROMANIA => BicCountry::Romania,
            Self::RUSSIA => BicCountry::Russia,
            Self::SAN_MARINO => BicCountry::SanMarino,
            Self::SLOVAKIA => BicCountry::Slovakia,
            Self::SPAIN => BicCountry::Spain,
            Self::SWEDEN => BicCountry::Sweden,
            Self::SWITZERLAND => BicCountry::Switzerland,
            Self::UNITED_KINGDOM => BicCountry::UnitedKingdom,
            Self::VATICAN_CITY => BicCountry::VaticanCity,
        }
    }
}

#[cfg(test)]
fn tdk_bic_to_js_bic(country: &BicCountry) -> JsBicCountry {
    // The only purpose of this function is to produce compile errors when BicCountry is expanded.
    // That way, a developer is reminded that this file also needs updates in case of a new
    // BicCountry.
    match country {
        BicCountry::Andorra => JsBicCountry::ANDORRA,
        BicCountry::Austria => JsBicCountry::AUSTRIA,
        BicCountry::Belgium => JsBicCountry::BELGIUM,
        BicCountry::Bulgaria => JsBicCountry::BULGARIA,
        BicCountry::Croatia => JsBicCountry::CROATIA,
        BicCountry::Cyprus => JsBicCountry::CYPRUS,
        BicCountry::CzechRepublic => JsBicCountry::CZECH_REPUBLIC,
        BicCountry::Denmark => JsBicCountry::DENMARK,
        BicCountry::Estonia => JsBicCountry::ESTONIA,
        BicCountry::Finland => JsBicCountry::FINLAND,
        BicCountry::France => JsBicCountry::FRANCE,
        BicCountry::Germany => JsBicCountry::GERMANY,
        BicCountry::Greece => JsBicCountry::GREECE,
        BicCountry::Hungary => JsBicCountry::HUNGARY,
        BicCountry::Iceland => JsBicCountry::ICELAND,
        BicCountry::Ireland => JsBicCountry::IRELAND,
        BicCountry::Italy => JsBicCountry::ITALY,
        BicCountry::Latvia => JsBicCountry::LATVIA,
        BicCountry::Liechtenstein => JsBicCountry::LIECHTENSTEIN,
        BicCountry::Lithuania => JsBicCountry::LITHUANIA,
        BicCountry::Luxembourg => JsBicCountry::LUXEMBOURG,
        BicCountry::Malta => JsBicCountry::MALTA,
        BicCountry::Moldova => JsBicCountry::MOLDOVA,
        BicCountry::Monaco => JsBicCountry::MONACO,
        BicCountry::Netherlands => JsBicCountry::NETHERLANDS,
        BicCountry::Norway => JsBicCountry::NORWAY,
        BicCountry::Poland => JsBicCountry::POLAND,
        BicCountry::Portugal => JsBicCountry::PORTUGAL,
        BicCountry::Romania => JsBicCountry::ROMANIA,
        BicCountry::Russia => JsBicCountry::RUSSIA,
        BicCountry::SanMarino => JsBicCountry::SAN_MARINO,
        BicCountry::Slovakia => JsBicCountry::SLOVAKIA,
        BicCountry::Spain => JsBicCountry::SPAIN,
        BicCountry::Sweden => JsBicCountry::SWEDEN,
        BicCountry::Switzerland => JsBicCountry::SWITZERLAND,
        BicCountry::UnitedKingdom => JsBicCountry::UNITED_KINGDOM,
        BicCountry::VaticanCity => JsBicCountry::VATICAN_CITY,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use strum::IntoEnumIterator;

    #[test]
    fn js_bic_country_contains_the_same_countries_as_tdk_bic_country() {
        for js_country in JsBicCountry::iter() {
            // when
            let tdk_country = js_country.to_tdk_bic_country();
            let result_js_country = tdk_bic_to_js_bic(&tdk_country);

            // then
            assert_eq!(result_js_country, js_country);
        }
    }
}
