use crate::util::random_util::push_random_chars;

pub fn iban_checksum(iso_code: &str, bban: &str) -> Result<String, String> {
    if iso_code.len() != 2 {
        return Err("Invalid country code".to_owned());
    }

    if !iso_code.bytes().all(|b| b.is_ascii_alphabetic()) {
        return Err("Country code must contain two letters".to_owned());
    }

    let mut remainder: u32 = 0;

    // 1. Move country code and checksum placeholder "00" to the end
    // 2. Replace letters with numbers (A=10, ..., Z=35)
    // 3. Calculate 98 - (number mod 97)
    for c in bban.bytes().chain(iso_code.bytes()).chain(b"00".to_owned()) {
        let value = match c {
            b'0'..=b'9' => u32::from(c - b'0'),
            b'A'..=b'Z' => u32::from(c - b'A' + 10),
            _ => return Err("Invalid character in BBAN".to_owned()),
        };

        if value < 10 {
            remainder = (remainder * 10 + value) % 97;
        } else {
            remainder = (remainder * 10 + value / 10) % 97;
            remainder = (remainder * 10 + value % 10) % 97;
        }
    }

    let checksum = 98 - remainder;

    Ok(format!("{checksum:02}"))
}

pub fn random_simple_iban(
    iso_code: &str,
    bank_code_chars: &[&str],
    bank_code_len: usize,
    account_number_chars: &[&str],
    account_number_len: usize,
) -> Result<String, String> {
    let mut bban = String::new();
    push_random_chars(&mut bban, bank_code_chars, bank_code_len)?;
    push_random_chars(&mut bban, account_number_chars, account_number_len)?;

    let checksum = iban_checksum(iso_code, &bban)?;
    Ok(format!("{iso_code}{checksum}{bban}"))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::random_test_util::{
        DEFAULT_MIN_UNIQUE_RATIO, LOOP_COUNT_RND_TEST, assert_random_result,
    };
    use crate::test_util::string_test_util::assert_string_contains_only;
    use crate::util::country_info::CountryInformation;
    use crate::util::random_util::{ALL_DIGITS, ALL_DIGITS_ALL_LETTERS, ALL_LETTERS};

    #[test]
    fn iban_checksum_returns_correct_checksum_when_input_is_valid() {
        // given
        let cases = [
            ("DE", "924696032812692945", "93"),
            ("ES", "07378757017304329924", "02"),
            ("IT", "G0847750497HYAIY4JB9PVO", "19"),
            ("NL", "PVQI1398326933", "49"),
            ("VA", "241867884564447636", "08"),
        ];

        for (iso_code, bban, expect) in cases {
            // when
            let result = iban_checksum(iso_code, bban);

            // then
            assert_eq!(result.unwrap(), expect);
        }
    }

    #[test]
    fn iban_checksum_returns_err_when_iso_code_length_neq_2() {
        // given
        let incorrect_iso_codes = ["", "D", "ABC"];
        let bban = "0999265OSEACLY40DG0XGCU";

        for iso_code in incorrect_iso_codes {
            // when
            let result = iban_checksum(iso_code, bban);

            // then
            assert!(result.is_err());
            assert_eq!(result.unwrap_err(), "Invalid country code".to_owned());
        }
    }

    #[test]
    fn iban_checksum_returns_err_when_iso_code_contains_non_alphabetic_char() {
        // given
        let non_ascii_alphabetic_iso_codes = ["3C", "A1", "Á"];
        let bban = "0999265OSEACLY40DG0XGCU";

        for iso_code in non_ascii_alphabetic_iso_codes {
            // when
            let result = iban_checksum(iso_code, bban);

            // then
            assert!(result.is_err());
            assert_eq!(
                result.unwrap_err(),
                "Country code must contain two letters".to_owned()
            );
        }
    }

    #[test]
    fn iban_checksum_returns_err_when_bban_contains_invalid_char() {
        // given
        let iso_code = CountryInformation::Greece.iso_3166_1_alpha_2();
        let bban_invalid_chars = ["ABCEFG123456a", "ABCEFG123456á", "ABCEFG123456🙈"];

        for bban in bban_invalid_chars {
            // when
            let result = iban_checksum(iso_code, bban);

            // then
            assert!(result.is_err());
            assert_eq!(result.unwrap_err(), "Invalid character in BBAN".to_owned());
        }
    }

    #[test]
    fn random_simple_iban_produces_correct_length_when_called() {
        // given
        let iso_code = CountryInformation::Austria.iso_3166_1_alpha_2();
        let bank_code_chars = ALL_DIGITS_ALL_LETTERS;
        let bank_code_len = 10;
        let account_number_chars = ALL_DIGITS_ALL_LETTERS;
        let account_number_len = 11;
        let expected_length = iso_code.len() + 2 + bank_code_len + account_number_len;

        // when
        let result = random_simple_iban(
            iso_code,
            bank_code_chars,
            bank_code_len,
            account_number_chars,
            account_number_len,
        )
        .unwrap();

        // then
        assert_eq!(result.len(), expected_length);
    }

    #[test]
    fn random_simple_iban_uses_only_allowed_chars_for_bank_code_when_called() {
        // given
        let iso_code = CountryInformation::Germany.iso_3166_1_alpha_2();
        let bank_code_chars = ALL_LETTERS;
        let bank_code_len = 10;
        let account_number_chars = ALL_DIGITS;
        let account_number_len = 10;

        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let result = random_simple_iban(
                iso_code,
                bank_code_chars,
                bank_code_len,
                account_number_chars,
                account_number_len,
            )
            .unwrap();

            // then
            let bank_code: String = result.chars().skip(4).take(bank_code_len).collect();
            assert_string_contains_only(&bank_code, bank_code_chars);
        }
    }

    #[test]
    fn random_simple_iban_uses_only_allowed_chars_for_account_number_when_called() {
        // given
        let iso_code = CountryInformation::Latvia.iso_3166_1_alpha_2();
        let bank_code_chars = ALL_LETTERS;
        let bank_code_len = 10;
        let account_number_chars = ALL_DIGITS;
        let account_number_len = 10;

        for _ in 0..LOOP_COUNT_RND_TEST {
            // when
            let result = random_simple_iban(
                iso_code,
                bank_code_chars,
                bank_code_len,
                account_number_chars,
                account_number_len,
            )
            .unwrap();

            // then
            let account_number: String = result.chars().skip(4 + bank_code_len).collect();
            assert_string_contains_only(&account_number, account_number_chars);
        }
    }

    #[test]
    fn random_simple_iban_produces_iso_code_at_beginning_when_called() {
        // given
        let iso_code = CountryInformation::Croatia.iso_3166_1_alpha_2();
        let bank_code_chars = ALL_DIGITS_ALL_LETTERS;
        let bank_code_len = 6;
        let account_number_chars = ALL_DIGITS_ALL_LETTERS;
        let account_number_len = 6;

        // when
        let result = random_simple_iban(
            iso_code,
            bank_code_chars,
            bank_code_len,
            account_number_chars,
            account_number_len,
        )
        .unwrap();

        // then
        let actual_iso_code: String = result.chars().take(2).collect();
        assert_eq!(actual_iso_code, iso_code);
    }

    #[test]
    fn random_simple_iban_produces_correct_checksum_when_called() {
        // given
        let iso_code = CountryInformation::Andorra.iso_3166_1_alpha_2();
        let bank_code_chars = ALL_DIGITS_ALL_LETTERS;
        let bank_code_len = 5;
        let account_number_chars = ALL_DIGITS_ALL_LETTERS;
        let account_number_len = 5;

        // when
        let result = random_simple_iban(
            iso_code,
            bank_code_chars,
            bank_code_len,
            account_number_chars,
            account_number_len,
        )
        .unwrap();

        // then
        let bban: String = result.chars().skip(4).collect();
        let checksum: String = result.chars().skip(2).take(2).collect();
        let expected_checksum = iban_checksum(iso_code, &bban).unwrap();

        assert_eq!(checksum, expected_checksum);
    }

    #[test]
    fn random_simple_iban_produces_random_results_when_called() {
        // given
        let iban_func = || {
            random_simple_iban(
                CountryInformation::Croatia.iso_3166_1_alpha_2(),
                ALL_DIGITS_ALL_LETTERS,
                6,
                ALL_DIGITS_ALL_LETTERS,
                6,
            )
        };

        // when / then
        assert_random_result(&iban_func, DEFAULT_MIN_UNIQUE_RATIO);
    }
}
