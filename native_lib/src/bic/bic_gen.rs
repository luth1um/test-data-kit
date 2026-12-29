use crate::bic::bic_util::{random_bank_code, random_branch_code, random_location_code};
use crate::util::country_info::CountryInformation;
use crate::util::generator_util::generate_multiple;
#[cfg(test)]
use strum_macros::EnumIter;

/// Represents all countries for which BIC generation is implemented.
#[cfg_attr(test, derive(EnumIter, Debug, Eq, Hash, PartialEq))]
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
    /// BIC country input for the Czech Republic.
    CzechRepublic,
    /// BIC country input for Denmark.
    Denmark,
    /// BIC country input for Estonia.
    Estonia,
    /// BIC country input for Finland.
    Finland,
    /// BIC country input for France.
    France,
    /// BIC country input for Germany.
    Germany,
    /// BIC country input for Greece.
    Greece,
    /// BIC country input for Hungary.
    Hungary,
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
    /// BIC country input for Portugal.
    Portugal,
    /// BIC country input for Romania.
    Romania,
    /// BIC country input for Russia.
    Russia,
    /// BIC country input for San Marino.
    SanMarino,
    /// BIC country input for Slovakia.
    Slovakia,
    /// BIC country input for Spain.
    Spain,
    /// BIC country input for Sweden.
    Sweden,
    /// BIC country input for Switzerland.
    Switzerland,
    /// BIC country input for the United Kingdom of Great Britain and Northern Ireland.
    UnitedKingdom,
    /// BIC country input for Vatican City.
    VaticanCity,
}

/// Generates a random BIC (Business Identifier Code) for the given country.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate a BIC for a country that is not available in the [`BicCountry`] enum,
/// you can use [`random_bic_for_code`]. However, if the country is available as part of the enum,
/// we recommend using the enum to avoid typos.
///
/// # Error Results
///
/// Normally, the generator should not return errors. Errors would only occur in case there are any
/// issues with the underlying random number generator. In these cases, we don't just panic to give
/// users of this lib the choice of what to do in case of an error.
///
/// # Example
///
/// ```rust
/// use test_data_kit::{random_bic, BicCountry};
///
/// let bic = random_bic(&BicCountry::Germany).unwrap();
///
/// let length_8_or_11 = bic.len() == 8 || bic.len() == 11;
/// assert!(length_8_or_11);
///
/// let country_code: String = bic.chars().skip(4).take(2).collect();
/// assert_eq!(country_code, "DE");
/// ```
pub fn random_bic(country: &BicCountry) -> Result<String, String> {
    let country_code = code_for_bic_country(country);
    random_bic_for_code(country_code)
}

/// Generates the specified amount of BICs (Business Identifier Codes) for the given country.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate BICs for a country that is not available in the [`BicCountry`] enum,
/// you can use [`random_bic_for_code_multiple`]. However, if the country is available as part of
/// the enum, we recommend using the enum to avoid typos.
///
/// # Error Results
///
/// The specified amount of BICs is expected to be positive (i.e., `amount > 0`). If this is not the
/// case, an error result is returned.
///
/// Apart from that, the generator should not return errors. Additional errors would only occur in
/// case there are any issues with the underlying random number generator. In these cases, we don't
/// just panic to give users of this lib the choice of what to do in case of an error.
///
/// # Example
///
/// ```rust
/// use test_data_kit::{random_bic, BicCountry, random_bic_multiple};
///
/// let codes = random_bic_multiple(&BicCountry::France, 10).unwrap();
///
/// assert_eq!(codes.len(), 10);
///
/// for bic in codes {
///     let country_code: String = bic.chars().skip(4).take(2).collect();
///     assert_eq!(country_code, "FR");
/// }
/// ```
pub fn random_bic_multiple(country: &BicCountry, amount: i32) -> Result<Vec<String>, String> {
    // TODO: change amount to u32 (requires non-negative check in wasm lib)
    let country_code = code_for_bic_country(country);
    random_bic_for_code_multiple(country_code, amount)
}

/// Generates a random BIC (Business Identifier Code) for the given country code.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate a BIC for a country that is available in the [`BicCountry`] enum, you
/// should use [`random_bic`] instead to avoid typos.
///
/// # Error Results
///
/// The country code is expected to be an upper-case ASCII two-letter input. If this is not the
/// case, an error result is returned.
///
/// Apart from that, the generator should not return errors. Additional errors would only occur in
/// case there are any issues with the underlying random number generator. In these cases, we don't
/// just panic to give users of this lib the choice of what to do in case of an error.
///
/// # Example
///
/// ```rust
/// use test_data_kit::{random_bic_for_code, BicCountry};
///
/// let country_code = "AB";
/// let bic_result = random_bic_for_code(country_code);
/// assert!(bic_result.is_ok());
/// let bic = bic_result.unwrap();
///
/// let length_8_or_11 = bic.len() == 8 || bic.len() == 11;
/// assert!(length_8_or_11);
///
/// let country_code: String = bic.chars().skip(4).take(2).collect();
/// assert_eq!(country_code, country_code);
///
/// let invalid = random_bic_for_code("C");
/// assert!(invalid.is_err());
/// ```
pub fn random_bic_for_code(country_code: &str) -> Result<String, String> {
    validate_bic_country_code(country_code)?;

    let bank_code = random_bank_code()?;
    let location_code = random_location_code()?;
    let branch_code = random_branch_code()?;

    Ok(format!(
        "{bank_code}{country_code}{location_code}{branch_code}"
    ))
}

/// Generates the specified amound of random BICs (Business Identifier Codes) for the given country
/// code.
///
/// BICs are generated such that they satisfy the official structure (e.g., the first four
/// characters can only be letters). Apart from that, the data is generated randomly, such that
/// overlaps with real-world data is purely coincidental.
///
/// If you want to generate a BIC for a country that is available in the [`BicCountry`] enum, you
/// should use [`random_bic_multiple`] instead to avoid typos.
///
/// # Error Results
///
/// The country code is expected to be an upper-case ASCII two-letter input. If this is not the
/// case, an error result is returned. Additionally, the specified amount of BICs is expected to be
/// positive (i.e., `amount > 0`). If this is not the case, an error result is returned.
///
/// Apart from that, the generator should not return errors. Additional errors would only occur in
/// case there are any issues with the underlying random number generator. In these cases, we don't
/// just panic to give users of this lib the choice of what to do in case of an error.
///
/// # Example
///
/// ```rust
/// use test_data_kit::{random_bic_for_code_multiple, BicCountry};
///
/// let country_code = "EF";
/// let amount = 7;
/// let bic_results = random_bic_for_code_multiple(country_code, amount).unwrap();
///
/// assert_eq!(bic_results.len(), amount as usize);
///
/// for bic in bic_results {
///     let country_code: String = bic.chars().skip(4).take(2).collect();
///     assert_eq!(country_code, country_code);
/// }
///
/// let invalid = random_bic_for_code_multiple("A1", amount);
/// assert!(invalid.is_err());
/// ```
pub fn random_bic_for_code_multiple(
    country_code: &str,
    amount: i32,
) -> Result<Vec<String>, String> {
    // TODO: change amount to u32 (requires non-negative check in wasm lib)
    validate_bic_country_code(country_code)?;
    let gen_fn = || random_bic_for_code(country_code);
    generate_multiple(&gen_fn, amount)
}

fn validate_bic_country_code(country_code: &str) -> Result<(), String> {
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
        BicCountry::CzechRepublic => CountryInformation::CzechRepublic.iso_3166_1_alpha_2(),
        BicCountry::Denmark => CountryInformation::Denmark.iso_3166_1_alpha_2(),
        BicCountry::Estonia => CountryInformation::Estonia.iso_3166_1_alpha_2(),
        BicCountry::Finland => CountryInformation::Finland.iso_3166_1_alpha_2(),
        BicCountry::France => CountryInformation::France.iso_3166_1_alpha_2(),
        BicCountry::Germany => CountryInformation::Germany.iso_3166_1_alpha_2(),
        BicCountry::Greece => CountryInformation::Greece.iso_3166_1_alpha_2(),
        BicCountry::Hungary => CountryInformation::Hungary.iso_3166_1_alpha_2(),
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
        BicCountry::Portugal => CountryInformation::Portugal.iso_3166_1_alpha_2(),
        BicCountry::Romania => CountryInformation::Romania.iso_3166_1_alpha_2(),
        BicCountry::Russia => CountryInformation::Russia.iso_3166_1_alpha_2(),
        BicCountry::SanMarino => CountryInformation::SanMarino.iso_3166_1_alpha_2(),
        BicCountry::Slovakia => CountryInformation::Slovakia.iso_3166_1_alpha_2(),
        BicCountry::Spain => CountryInformation::Spain.iso_3166_1_alpha_2(),
        BicCountry::Sweden => CountryInformation::Sweden.iso_3166_1_alpha_2(),
        BicCountry::Switzerland => CountryInformation::Switzerland.iso_3166_1_alpha_2(),
        BicCountry::UnitedKingdom => CountryInformation::UnitedKingdom.iso_3166_1_alpha_2(),
        BicCountry::VaticanCity => CountryInformation::VaticanCity.iso_3166_1_alpha_2(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::random_test_util::{
        DEFAULT_MIN_UNIQUE_RATIO, LOOP_COUNT_RND_TEST, assert_random_content, assert_random_result,
    };
    use crate::test_util::string_test_util::assert_string_contains_only;
    use crate::util::random_util::{
        ALL_DIGITS_ALL_LETTERS, ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O,
        ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS, ALL_LETTERS,
    };
    use std::collections::HashMap;
    use std::iter::repeat_with;
    use strum::IntoEnumIterator;

    #[test]
    fn random_bic_has_random_output_when_called() {
        // when / then
        assert_random_result(
            &(|| random_bic(&BicCountry::Liechtenstein)),
            DEFAULT_MIN_UNIQUE_RATIO,
        );
    }

    #[test]
    fn random_bic_sometimes_returns_length_8_when_called() {
        // when / then
        let has_length_8 = repeat_with(|| random_bic(&BicCountry::Austria).unwrap())
            .take(LOOP_COUNT_RND_TEST)
            .any(|bic| bic.len() == 8);

        assert!(has_length_8);
    }

    #[test]
    fn random_bic_sometimes_returns_length_11_when_called() {
        // when / then
        let has_length_11 = repeat_with(|| random_bic(&BicCountry::Germany).unwrap())
            .take(LOOP_COUNT_RND_TEST)
            .any(|bic| bic.len() == 11);

        assert!(has_length_11);
    }

    #[test]
    fn random_bic_starts_with_a_bank_code_when_called() {
        // when
        let bank_codes: Vec<String> = repeat_with(|| random_bic(&BicCountry::Lithuania).unwrap())
            .take(LOOP_COUNT_RND_TEST)
            .map(|bic| bic.chars().take(4).collect())
            .collect();

        // then
        for bank_code in bank_codes {
            assert_string_contains_only(&bank_code, ALL_LETTERS);
        }
    }

    #[test]
    fn random_bic_contains_location_code_when_called() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let bic = random_bic(&BicCountry::Poland).unwrap();
            let loc_first = bic.chars().nth(6).unwrap().to_string();
            let loc_second = bic.chars().nth(7).unwrap().to_string();

            // then
            assert_string_contains_only(&loc_first, ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS);
            assert_string_contains_only(&loc_second, ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O);
        }
    }

    #[test]
    fn random_bic_ends_with_optional_branch_code_when_called() {
        // when
        let branch_codes: Vec<String> = repeat_with(|| random_bic(&BicCountry::Poland).unwrap())
            .take(LOOP_COUNT_RND_TEST)
            .filter(|bic| bic.len() == 11)
            .map(|bic| bic.chars().skip(8).collect())
            .collect();

        // then
        assert!(!branch_codes.is_empty());

        for branch_code in branch_codes {
            assert_string_contains_only(&branch_code, ALL_DIGITS_ALL_LETTERS);
        }
    }

    #[test]
    fn random_bic_has_correct_country_code_for_every_bic_country() {
        // given
        let expected_country_codes = HashMap::from([
            (BicCountry::Andorra, "AD"),
            (BicCountry::Austria, "AT"),
            (BicCountry::Belgium, "BE"),
            (BicCountry::Bulgaria, "BG"),
            (BicCountry::Croatia, "HR"),
            (BicCountry::Cyprus, "CY"),
            (BicCountry::CzechRepublic, "CZ"),
            (BicCountry::Denmark, "DK"),
            (BicCountry::Estonia, "EE"),
            (BicCountry::Finland, "FI"),
            (BicCountry::France, "FR"),
            (BicCountry::Germany, "DE"),
            (BicCountry::Greece, "GR"),
            (BicCountry::Hungary, "HU"),
            (BicCountry::Iceland, "IS"),
            (BicCountry::Ireland, "IE"),
            (BicCountry::Italy, "IT"),
            (BicCountry::Latvia, "LV"),
            (BicCountry::Liechtenstein, "LI"),
            (BicCountry::Lithuania, "LT"),
            (BicCountry::Luxembourg, "LU"),
            (BicCountry::Malta, "MT"),
            (BicCountry::Moldova, "MD"),
            (BicCountry::Monaco, "MC"),
            (BicCountry::Netherlands, "NL"),
            (BicCountry::Norway, "NO"),
            (BicCountry::Poland, "PL"),
            (BicCountry::Portugal, "PT"),
            (BicCountry::Romania, "RO"),
            (BicCountry::Russia, "RU"),
            (BicCountry::SanMarino, "SM"),
            (BicCountry::Slovakia, "SK"),
            (BicCountry::Spain, "ES"),
            (BicCountry::Sweden, "SE"),
            (BicCountry::Switzerland, "CH"),
            (BicCountry::UnitedKingdom, "GB"),
            (BicCountry::VaticanCity, "VA"),
        ]);

        for country in BicCountry::iter() {
            let expected_option = expected_country_codes.get(&country);
            assert!(
                expected_option.is_some(),
                "{:?} should be in vec of expected codes",
                country
            );
            let expected = *expected_option.unwrap();

            // when
            let bic = random_bic(&country).unwrap();
            let actual: String = bic.chars().skip(4).take(2).collect();

            // then
            assert_eq!(
                actual, expected,
                "Expected '{}' for {:?}, but got {}",
                expected, country, actual
            );
        }
    }

    #[test]
    fn random_bic_multiple_has_random_output_when_called() {
        // when
        let bics = random_bic_multiple(&BicCountry::Bulgaria, LOOP_COUNT_RND_TEST as i32).unwrap();

        // then
        assert_random_content(&bics, DEFAULT_MIN_UNIQUE_RATIO);
    }

    #[test]
    fn random_bic_multiple_sometimes_returns_length_8_when_called() {
        // when / then
        let has_length_8 = random_bic_multiple(&BicCountry::Belgium, LOOP_COUNT_RND_TEST as i32)
            .unwrap()
            .iter()
            .any(|bic| bic.len() == 8);

        assert!(has_length_8);
    }

    #[test]
    fn random_bic_multiple_sometimes_returns_length_11_when_called() {
        // when / then
        let has_length_11 = random_bic_multiple(&BicCountry::Belgium, LOOP_COUNT_RND_TEST as i32)
            .unwrap()
            .iter()
            .any(|bic| bic.len() == 11);

        assert!(has_length_11);
    }

    #[test]
    fn random_bic_multiple_starts_with_a_bank_code_when_called() {
        // when
        let bank_codes: Vec<String> =
            random_bic_multiple(&BicCountry::Luxembourg, LOOP_COUNT_RND_TEST as i32)
                .unwrap()
                .iter()
                .map(|bic| bic.chars().take(4).collect())
                .collect();

        // then
        for bank_code in bank_codes {
            assert_string_contains_only(&bank_code, ALL_LETTERS);
        }
    }

    #[test]
    fn random_bic_multiple_contains_location_code_when_called() {
        // when
        let bics = random_bic_multiple(&BicCountry::Belgium, LOOP_COUNT_RND_TEST as i32).unwrap();

        // then
        for bic in bics {
            let loc_first = bic.chars().nth(6).unwrap().to_string();
            let loc_second = bic.chars().nth(7).unwrap().to_string();

            assert_string_contains_only(&loc_first, ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS);
            assert_string_contains_only(&loc_second, ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O);
        }
    }

    #[test]
    fn random_bic_multiple_ends_with_optional_branch_code_when_called() {
        // when
        let branch_codes: Vec<String> =
            random_bic_multiple(&BicCountry::Malta, LOOP_COUNT_RND_TEST as i32)
                .unwrap()
                .iter()
                .filter(|bic| bic.len() == 11)
                .map(|bic| bic.chars().skip(8).collect())
                .collect();

        // then
        assert!(!branch_codes.is_empty());

        for branch_code in branch_codes {
            assert_string_contains_only(&branch_code, ALL_DIGITS_ALL_LETTERS);
        }
    }

    #[test]
    fn random_bic_for_code_has_random_output_when_called() {
        // when / then
        assert_random_result(&(|| random_bic_for_code("AB")), DEFAULT_MIN_UNIQUE_RATIO);
    }

    #[test]
    fn random_bic_for_code_sometimes_returns_length_8_when_called() {
        // when / then
        let has_length_8 = repeat_with(|| random_bic_for_code("CD").unwrap())
            .take(LOOP_COUNT_RND_TEST)
            .any(|bic| bic.len() == 8);

        assert!(has_length_8);
    }

    #[test]
    fn random_bic_for_code_sometimes_returns_length_11_when_called() {
        // when / then
        let has_length_11 = repeat_with(|| random_bic_for_code("EF").unwrap())
            .take(LOOP_COUNT_RND_TEST)
            .any(|bic| bic.len() == 11);

        assert!(has_length_11);
    }

    #[test]
    fn random_bic_for_code_starts_with_a_bank_code_when_called() {
        // when
        let bank_codes: Vec<String> = repeat_with(|| random_bic_for_code("GH").unwrap())
            .take(LOOP_COUNT_RND_TEST)
            .map(|bic| bic.chars().take(4).collect())
            .collect();

        // then
        for bank_code in bank_codes {
            assert_string_contains_only(&bank_code, ALL_LETTERS);
        }
    }

    #[test]
    fn random_bic_for_code_contains_location_code_when_called() {
        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let bic = random_bic_for_code("IJ").unwrap();
            let loc_first = bic.chars().nth(6).unwrap().to_string();
            let loc_second = bic.chars().nth(7).unwrap().to_string();

            // then
            assert_string_contains_only(&loc_first, ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS);
            assert_string_contains_only(&loc_second, ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O);
        }
    }

    #[test]
    fn random_bic_for_code_ends_with_optional_branch_code_when_called() {
        // when
        let branch_codes: Vec<String> = repeat_with(|| random_bic_for_code("KL").unwrap())
            .take(LOOP_COUNT_RND_TEST)
            .filter(|bic| bic.len() == 11)
            .map(|bic| bic.chars().skip(8).collect())
            .collect();

        // then
        assert!(!branch_codes.is_empty());

        for branch_code in branch_codes {
            assert_string_contains_only(&branch_code, ALL_DIGITS_ALL_LETTERS);
        }
    }

    #[test]
    fn random_bic_for_code_multiple_has_random_output_when_called() {
        // when
        let bics = random_bic_for_code_multiple("MN", LOOP_COUNT_RND_TEST as i32).unwrap();

        // then
        assert_random_content(&bics, DEFAULT_MIN_UNIQUE_RATIO);
    }

    #[test]
    fn random_bic_for_code_multiple_sometimes_returns_length_8_when_called() {
        // when / then
        let has_length_8 = random_bic_for_code_multiple("OP", LOOP_COUNT_RND_TEST as i32)
            .unwrap()
            .iter()
            .any(|bic| bic.len() == 8);

        assert!(has_length_8);
    }

    #[test]
    fn random_bic_for_code_multiple_sometimes_returns_length_11_when_called() {
        // when / then
        let has_length_11 = random_bic_for_code_multiple("QR", LOOP_COUNT_RND_TEST as i32)
            .unwrap()
            .iter()
            .any(|bic| bic.len() == 11);

        assert!(has_length_11);
    }

    #[test]
    fn random_bic_for_code_multiple_starts_with_a_bank_code_when_called() {
        // when
        let bank_codes: Vec<String> =
            random_bic_for_code_multiple("ST", LOOP_COUNT_RND_TEST as i32)
                .unwrap()
                .iter()
                .map(|bic| bic.chars().take(4).collect())
                .collect();

        // then
        for bank_code in bank_codes {
            assert_string_contains_only(&bank_code, ALL_LETTERS);
        }
    }

    #[test]
    fn random_bic_for_code_multiple_contains_location_code_when_called() {
        // when
        random_bic_for_code_multiple("UV", LOOP_COUNT_RND_TEST as i32)
            .unwrap()
            .iter()
            .for_each(|bic| {
                let loc_first = bic.chars().nth(6).unwrap().to_string();
                let loc_second = bic.chars().nth(7).unwrap().to_string();

                // then
                assert_string_contains_only(&loc_first, ALL_DIGITS_EXCEPT_0_1_AND_ALL_LETTERS);
                assert_string_contains_only(&loc_second, ALL_DIGITS_AND_ALL_LETTERS_EXCEPT_O);
            });
    }

    #[test]
    fn random_bic_for_code_multiple_ends_with_optional_branch_code_when_called() {
        // when
        let branch_codes: Vec<String> =
            random_bic_for_code_multiple("WX", LOOP_COUNT_RND_TEST as i32)
                .unwrap()
                .iter()
                .filter(|bic| bic.len() == 11)
                .map(|bic| bic.chars().skip(8).collect())
                .collect();

        // then
        assert!(!branch_codes.is_empty());

        for branch_code in branch_codes {
            assert_string_contains_only(&branch_code, ALL_DIGITS_ALL_LETTERS);
        }
    }
}
