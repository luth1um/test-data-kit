#[cfg(test)]
use strum_macros::EnumIter;
use test_data_kit::IbanCountry;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = IBAN_COUNTRY)]
#[cfg_attr(test, derive(EnumIter, Debug))]
#[derive(PartialEq)]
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
            Self::ANDORRA => IbanCountry::ANDORRA,
            Self::AUSTRIA => IbanCountry::AUSTRIA,
            Self::CROATIA => IbanCountry::CROATIA,
            Self::CYPRUS => IbanCountry::CYPRUS,
            Self::GERMANY => IbanCountry::GERMANY,
            Self::GREECE => IbanCountry::GREECE,
            Self::ICELAND => IbanCountry::ICELAND,
            Self::IRELAND => IbanCountry::IRELAND,
            Self::LATVIA => IbanCountry::LATVIA,
        }
    }
}

#[cfg(test)]
fn tdk_iban_to_js_iban(country: &IbanCountry) -> JsIbanCountry {
    // The only purpose of this function is to produce compile errors when IbanCountry is expanded.
    // That way, a developer is reminded that this file also needs updates in case of a new IbanCountry.
    match country {
        IbanCountry::ANDORRA => JsIbanCountry::ANDORRA,
        IbanCountry::AUSTRIA => JsIbanCountry::AUSTRIA,
        IbanCountry::CROATIA => JsIbanCountry::CROATIA,
        IbanCountry::CYPRUS => JsIbanCountry::CYPRUS,
        IbanCountry::GERMANY => JsIbanCountry::GERMANY,
        IbanCountry::GREECE => JsIbanCountry::GREECE,
        IbanCountry::ICELAND => JsIbanCountry::ICELAND,
        IbanCountry::IRELAND => JsIbanCountry::IRELAND,
        IbanCountry::LATVIA => JsIbanCountry::LATVIA,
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
