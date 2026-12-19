use crate::bic::bic_util::{random_bank_code, random_branch_code, random_location_code};
use crate::util::country_info::CountryInformation;
use crate::util::generator_util::generate_multiple;

/// Represents all countries for which an BIC generation is implemented.
pub enum BicCountry {
    Andorra,
    Austria,
    Belgium,
    Bulgaria,
    Croatia,
    Cyprus,
    France,
    Germany,
    Greece,
    Iceland,
    Ireland,
    Italy,
    Latvia,
    Liechtenstein,
    Lithuania,
    Luxembourg,
    Malta,
    Moldova,
    Monaco,
    Netherlands,
    Norway,
    Poland,
    Romania,
    Russia,
    SanMarino,
    Spain,
    Switzerland,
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
