#[cfg(test)]
use strum_macros::EnumIter;

#[cfg_attr(test, derive(EnumIter))]
pub enum CountryInformation {
    Andorra,
    Austria,
    Belgium,
    Bulgaria,
    Croatia,
    Cyprus,
    CzechRepublic,
    Denmark,
    Estonia,
    Finland,
    France,
    Germany,
    Greece,
    Hungary,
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
    Portugal,
    Romania,
    Russia,
    SanMarino,
    Slovakia,
    Spain,
    Sweden,
    Switzerland,
    UnitedKingdom,
    VaticanCity,
}

impl CountryInformation {
    pub fn iso_3166_1_alpha_2(&self) -> &'static str {
        match self {
            CountryInformation::Andorra => "AD",
            CountryInformation::Austria => "AT",
            CountryInformation::Belgium => "BE",
            CountryInformation::Bulgaria => "BG",
            CountryInformation::Croatia => "HR",
            CountryInformation::Cyprus => "CY",
            CountryInformation::CzechRepublic => "CZ",
            CountryInformation::Denmark => "DK",
            CountryInformation::Estonia => "EE",
            CountryInformation::Finland => "FI",
            CountryInformation::France => "FR",
            CountryInformation::Germany => "DE",
            CountryInformation::Greece => "GR",
            CountryInformation::Hungary => "HU",
            CountryInformation::Iceland => "IS",
            CountryInformation::Italy => "IT",
            CountryInformation::Ireland => "IE",
            CountryInformation::Latvia => "LV",
            CountryInformation::Liechtenstein => "LI",
            CountryInformation::Lithuania => "LT",
            CountryInformation::Luxembourg => "LU",
            CountryInformation::Malta => "MT",
            CountryInformation::Moldova => "MD",
            CountryInformation::Monaco => "MC",
            CountryInformation::Netherlands => "NL",
            CountryInformation::Norway => "NO",
            CountryInformation::Poland => "PL",
            CountryInformation::Portugal => "PT",
            CountryInformation::Romania => "RO",
            CountryInformation::Russia => "RU",
            CountryInformation::SanMarino => "SM",
            CountryInformation::Slovakia => "SK",
            CountryInformation::Spain => "ES",
            CountryInformation::Sweden => "SE",
            CountryInformation::Switzerland => "CH",
            CountryInformation::UnitedKingdom => "GB",
            CountryInformation::VaticanCity => "VA",
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::string_test_util::assert_string_contains_only;
    use crate::util::random_util::ALL_LETTERS;
    use std::collections::HashSet;
    use strum::IntoEnumIterator;

    #[test]
    fn iso_3166_1_alpha_2_has_different_output_for_all_countries() {
        // given
        let country_count = CountryInformation::iter().count();
        let mut unique_results: HashSet<&str> = HashSet::with_capacity(country_count);

        // when
        for country in CountryInformation::iter() {
            let result = country.iso_3166_1_alpha_2();
            unique_results.insert(result);
        }

        // then
        assert_eq!(unique_results.len(), country_count);
    }

    #[test]
    fn iso_3166_1_alpha_2_has_two_letter_output_for_all_countries() {
        for country in CountryInformation::iter() {
            // when
            let result = country.iso_3166_1_alpha_2();

            // then
            assert_eq!(result.len(), 2);
            assert_string_contains_only(result, ALL_LETTERS);
        }
    }

    #[test]
    fn iso_3166_1_alpha_2_has_uppercase_ascii_output_for_all_countries() {
        for country in CountryInformation::iter() {
            // when
            let result = country.iso_3166_1_alpha_2();

            // then
            for char in result.chars() {
                assert!(char.is_uppercase());
                assert!(char.is_ascii_alphabetic());
            }
        }
    }
}
