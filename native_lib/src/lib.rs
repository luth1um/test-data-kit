#![warn(missing_docs)]
#![doc = include_str!("../README.md")]

pub use bic::bic_gen::{
    BicCountry, random_bic, random_bic_for_code, random_bic_for_code_multiple, random_bic_multiple,
};
pub use iban::iban_gen::{IbanCountry, random_iban, random_iban_multiple};

mod bic;
mod iban;
#[cfg(test)]
mod test_util;
mod util;
