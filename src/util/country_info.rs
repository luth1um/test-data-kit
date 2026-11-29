pub enum CountryInformation {
    Andorra,
    Austria,
    Croatia,
    Cyprus,
    Germany,
    Greece,
    Iceland,
    Ireland,
    Latvia,
}

impl CountryInformation {
    pub fn iso_3166_1_alpha_2(&self) -> &'static str {
        // TODO: write tests
        match self {
            CountryInformation::Andorra => "AD",
            CountryInformation::Austria => "AT",
            CountryInformation::Croatia => "HR",
            CountryInformation::Cyprus => "CY",
            CountryInformation::Germany => "DE",
            CountryInformation::Greece => "GR",
            CountryInformation::Iceland => "IS",
            CountryInformation::Ireland => "IE",
            CountryInformation::Latvia => "LV",
        }
    }
}
