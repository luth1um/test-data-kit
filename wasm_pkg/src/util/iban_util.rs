#[cfg(test)]
use strum_macros::EnumIter;
use test_data_kit::IbanCountry;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = IbanCountry)]
#[cfg_attr(test, derive(EnumIter, Debug))]
#[derive(PartialEq)] // TODO: do I really need this outside of tests?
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
}

impl JsIbanCountry {
    pub fn to_tdk_iban_country(&self) -> IbanCountry {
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
