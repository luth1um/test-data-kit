use test_data_kit::{IbanCountry, random_iban, random_iban_multiple};

const LOOP_COUNT_RND_TEST: usize = 1000;
const IBAN_MIN_LENGTH: usize = 15; // shortest IBAN: Norway
const IBAN_MAX_LENGTH: usize = 33; // longest IBAN: Russia

#[test]
fn random_iban_returns_random_iban_when_called() {
    // given
    let iban_fn = || random_iban(&IbanCountry::Greece).unwrap();

    // when
    let iban1 = iban_fn();
    let iban2 = iban_fn();

    // then
    assert_ne!(iban1, iban2);
}

#[test]
fn random_iban_returns_str_with_expected_length_when_called() {
    for _ in 0..LOOP_COUNT_RND_TEST {
        // when
        let iban = random_iban(&IbanCountry::Ireland).unwrap();

        // then
        assert!(
            iban.len() >= IBAN_MIN_LENGTH,
            "IBAN {} should have min length {}",
            iban,
            IBAN_MIN_LENGTH
        );
        assert!(
            iban.len() <= IBAN_MAX_LENGTH,
            "IBAN {} should have max length {}",
            iban,
            IBAN_MAX_LENGTH
        );
    }
}

#[test]
fn random_iban_multiple_returns_random_iban_when_called() {
    // given
    let amount = 2;

    // when
    let ibans = random_iban_multiple(&IbanCountry::Latvia, amount).unwrap();

    // then
    assert!(!ibans.is_empty());

    let iban1 = ibans.first().unwrap();
    let iban2 = ibans.last().unwrap();
    assert_ne!(iban1, iban2);
}

#[test]
fn random_iban_multiple_returns_str_with_expected_length_when_called() {
    // when
    let ibans = random_iban_multiple(&IbanCountry::Germany, LOOP_COUNT_RND_TEST as u32).unwrap();

    // then
    assert!(!ibans.is_empty());

    ibans.iter().for_each(|iban| {
        assert!(
            iban.len() >= IBAN_MIN_LENGTH,
            "IBAN {} should have min length {}",
            iban,
            IBAN_MIN_LENGTH
        );
        assert!(
            iban.len() <= IBAN_MAX_LENGTH,
            "IBAN {} should have max length {}",
            iban,
            IBAN_MAX_LENGTH
        );
    });
}

#[test]
fn random_iban_multiple_returns_specified_amount_when_called() {
    // given
    let amount = 23;

    // when
    let results = random_iban_multiple(&IbanCountry::Austria, amount).unwrap();

    // then
    assert_eq!(results.len(), amount as usize);
}

#[test]
fn random_iban_multiple_returns_err_when_amount_is_zero() {
    // given
    let invalid_amount = 0;

    // when
    let results = random_iban_multiple(&IbanCountry::Austria, invalid_amount);

    // then
    assert!(results.is_err());
    assert_eq!(results.unwrap_err(), "Amount must be greater than 0");
}
