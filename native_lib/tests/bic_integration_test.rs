use test_data_kit::{random_bic_for_code, random_bic_for_code_multiple, random_bic_multiple, BicCountry, random_bic};

#[test]
fn random_bic_returns_random_bic_when_called() {
    // given
    let bic_gen = || random_bic(&BicCountry::Monaco);

    // when
    let first = bic_gen();
    let second = bic_gen();

    // then
    assert_ne!(first, second);
}

#[test]
fn random_bic_returns_only_length_8_or_11_for_every_bic_country_when_called() {
    // TODO: implement test
}

#[test]
fn random_bic_multiple_returns_random_bic_when_called() {
    // TODO: implement test
}

#[test]
fn random_bic_multiple_returns_specified_amount_when_called() {
    // TODO: implement test
}

#[test]
fn random_bic_multiple_returns_only_length_8_or_11_for_every_bic_country_when_called() {
    // TODO: implement test
}

#[test]
fn random_bic_multiple_returns_err_when_amount_is_zero() {
    // given
    let invalid_amount = 0;

    // when
    let result = random_bic_multiple(&BicCountry::Italy, invalid_amount);

    // then
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "Amount must be greater than 0");
}

#[test]
fn random_bic_for_code_returns_random_bic_when_called() {
    // TODO: implement test
}

#[test]
fn random_bic_for_code_returns_only_length_8_or_11_for_every_bic_country_when_called() {
    // TODO: implement test
}

#[test]
fn random_bic_for_code_returns_err_when_country_code_is_invalid() {
    // given
    let invalid_country_codes = ["A", "ABC", "ab", "11", "ÒÓ"];

    for invalid_code in invalid_country_codes {
        // when
        let result = random_bic_for_code(invalid_code);

        // then
        assert!(result.is_err());
    }
}

#[test]
fn random_bic_for_code_multiple_returns_random_bic_when_called() {
    // TODO: implement test
}

#[test]
fn random_bic_for_code_multiple_returns_specified_amount_when_called() {
    // TODO: implement test
}

#[test]
fn random_bic_for_code_multiple_returns_only_length_8_or_11_for_every_bic_country_when_called()
 {
    // TODO: implement test
}

#[test]
fn random_bic_for_code_multiple_returns_err_when_country_code_is_invalid() {
    // given
    let invalid_country_codes = ["A", "ABC", "ab", "11", "ÒÓ"];

    for invalid_code in invalid_country_codes {
        // when
        let result = random_bic_for_code_multiple(invalid_code, 2);

        // then
        assert!(result.is_err());
    }
}

#[test]
fn random_bic_for_code_multiple_returns_err_when_amount_is_zero() {
    // given
    let invalid_amount = 0;

    // when
    let result = random_bic_for_code_multiple("AB", invalid_amount);

    // then
    assert!(result.is_err());
    assert_eq!(result.unwrap_err(), "Amount must be greater than 0");
}
