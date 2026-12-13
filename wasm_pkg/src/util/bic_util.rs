use wasm_bindgen::prelude::wasm_bindgen;

#[wasm_bindgen(js_name = BicCountry)]
#[allow(non_camel_case_types)] // use UPPER_CASE as this is exported to JavaScript
#[allow(clippy::upper_case_acronyms)] // use UPPER_CASE as this is exported to JavaScript
pub enum JsBicCountry {
    ANDORRA,
    AUSTRIA,
    BELGIUM,
    BULGARIA,
    CROATIA,
    CYPRUS,
    FRANCE,
    GERMANY,
    GREECE,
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
    ROMANIA,
    RUSSIA,
    SAN_MARINO,
    SPAIN,
    SWITZERLAND,
    VATICAN_CITY,
}
