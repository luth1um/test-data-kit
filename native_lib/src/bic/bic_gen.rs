use crate::bic::bic_util::{random_bank_code, random_branch_code, random_location_code};
use crate::util::country_info::CountryInformation;
use crate::util::generator_util::generate_multiple;

/// Represents all countries for which BIC generation is implemented.
pub enum BicCountry {
    /// BIC country input for Andorra.
    Andorra,
    /// BIC country input for Austria.
    Austria,
    /// BIC country input for Belgium.
    Belgium,
    /// BIC country input for Bulgaria.
    Bulgaria,
    /// BIC country input for Croatia.
    Croatia,
    /// BIC country input for Cyprus.
    Cyprus,
    /// BIC country input for France.
    France,
    /// BIC country input for Germany.
    Germany,
    /// BIC country input for Greece.
    Greece,
    /// BIC country input for Iceland.
    Iceland,
    /// BIC country input for Ireland.
    Ireland,
    /// BIC country input for Italy.
    Italy,
    /// BIC country input for Latvia.
    Latvia,
    /// BIC country input for Liechtenstein.
    Liechtenstein,
    /// BIC country input for Lithuania.
    Lithuania,
    /// BIC country input for Luxembourg.
    Luxembourg,
    /// BIC country input for Malta.
    Malta,
    /// BIC country input for Moldova.
    Moldova,
    /// BIC country input for Monaco.
    Monaco,
    /// BIC country input for the Netherlands.
    Netherlands,
    /// BIC country input for Norway.
    Norway,
    /// BIC country input for Poland.
    Poland,
    /// BIC country input for Romania.
    Romania,
    /// BIC country input for Russia.
    Russia,
    /// BIC country input for San Marino.
    SanMarino,
    /// BIC country input for Spain.
    Spain,
    /// BIC country input for Switzerland.
    Switzerland,
    /// BIC country input for Vatican City.
    VaticanCity,
}

pub fn generate_random_bic(country: &BicCountry) -> Result<String, String> {
    // TODO: write tests
    let country_code = code_for_bic_country(country);
    generate_random_bic_for_code(country_code)
}

pub fn generate_random_bic_multiple(
    country: &BicCountry,
    amount: i32,
) -> Result<Vec<String>, String> {
    // TODO: write tests
    let country_code = code_for_bic_country(country);
    generate_random_bic_for_code_multiple(country_code, amount)
}

pub fn generate_random_bic_for_code(country_code: &str) -> Result<String, String> {
    // TODO: write tests
    let bank_code = random_bank_code()?;
    let location_code = random_location_code()?;
    let branch_code = random_branch_code()?;
    Ok(format!(
        "{bank_code}{country_code}{location_code}{branch_code}"
    ))
}

pub fn generate_random_bic_for_code_multiple(
    country_code: &str,
    amount: i32,
) -> Result<Vec<String>, String> {
    // TODO: write tests
    let gen_fn = || generate_random_bic_for_code(country_code);
    generate_multiple(&gen_fn, amount)
}

pub fn validate_bic_country_code(country_code: &str) -> Result<(), String> {
    // TODO: write tests
    if country_code.len() != 2 {
        return Err(format!(
            "Country code must consist of two chars (found {country_code})"
        ));
    }
    if !country_code.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Err(format!(
            "Country code must be upper-case ASCII alphabetic only (found {country_code})"
        ));
    }
    let upper_cased = country_code.to_uppercase();
    if country_code != upper_cased {
        return Err(format!(
            "Country code must be upper case only (found {country_code}, expected {upper_cased})"
        ));
    }
    Ok(())
}

fn code_for_bic_country(country: &BicCountry) -> &str {
    match country {
        BicCountry::Andorra => CountryInformation::Andorra.iso_3166_1_alpha_2(),
        BicCountry::Austria => CountryInformation::Austria.iso_3166_1_alpha_2(),
        BicCountry::Belgium => CountryInformation::Belgium.iso_3166_1_alpha_2(),
        BicCountry::Bulgaria => CountryInformation::Bulgaria.iso_3166_1_alpha_2(),
        BicCountry::Croatia => CountryInformation::Croatia.iso_3166_1_alpha_2(),
        BicCountry::Cyprus => CountryInformation::Cyprus.iso_3166_1_alpha_2(),
        BicCountry::France => CountryInformation::France.iso_3166_1_alpha_2(),
        BicCountry::Germany => CountryInformation::Germany.iso_3166_1_alpha_2(),
        BicCountry::Greece => CountryInformation::Greece.iso_3166_1_alpha_2(),
        BicCountry::Iceland => CountryInformation::Iceland.iso_3166_1_alpha_2(),
        BicCountry::Ireland => CountryInformation::Ireland.iso_3166_1_alpha_2(),
        BicCountry::Italy => CountryInformation::Italy.iso_3166_1_alpha_2(),
        BicCountry::Latvia => CountryInformation::Latvia.iso_3166_1_alpha_2(),
        BicCountry::Liechtenstein => CountryInformation::Liechtenstein.iso_3166_1_alpha_2(),
        BicCountry::Lithuania => CountryInformation::Lithuania.iso_3166_1_alpha_2(),
        BicCountry::Luxembourg => CountryInformation::Luxembourg.iso_3166_1_alpha_2(),
        BicCountry::Malta => CountryInformation::Malta.iso_3166_1_alpha_2(),
        BicCountry::Moldova => CountryInformation::Moldova.iso_3166_1_alpha_2(),
        BicCountry::Monaco => CountryInformation::Monaco.iso_3166_1_alpha_2(),
        BicCountry::Netherlands => CountryInformation::Netherlands.iso_3166_1_alpha_2(),
        BicCountry::Norway => CountryInformation::Norway.iso_3166_1_alpha_2(),
        BicCountry::Poland => CountryInformation::Poland.iso_3166_1_alpha_2(),
        BicCountry::Romania => CountryInformation::Romania.iso_3166_1_alpha_2(),
        BicCountry::Russia => CountryInformation::Russia.iso_3166_1_alpha_2(),
        BicCountry::SanMarino => CountryInformation::SanMarino.iso_3166_1_alpha_2(),
        BicCountry::Spain => CountryInformation::Spain.iso_3166_1_alpha_2(),
        BicCountry::Switzerland => CountryInformation::Switzerland.iso_3166_1_alpha_2(),
        BicCountry::VaticanCity => CountryInformation::VaticanCity.iso_3166_1_alpha_2(),
    }
}
