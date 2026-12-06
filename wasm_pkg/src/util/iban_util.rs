use test_data_kit::IbanCountry;
use wasm_bindgen::prelude::*;

#[wasm_bindgen(js_name = IBAN_COUNTRY)]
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
        // TODO: write tests (e.g. enum has same size as original)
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
