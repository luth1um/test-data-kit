const ERR_MESSAGE_NON_NEGATIVE: &str = "Input must be non-negative";

pub trait ToUnsigned {
    type Output;
    fn to_unsigned(self) -> Result<Self::Output, String>;
}

pub fn map_to_unsigned<T: ToUnsigned>(input: T) -> Result<T::Output, String> {
    input.to_unsigned()
}

impl ToUnsigned for i8 {
    type Output = u8;

    fn to_unsigned(self) -> Result<Self::Output, String> {
        match u8::try_from(self) {
            Ok(x) => Ok(x),
            Err(_) => Err(ERR_MESSAGE_NON_NEGATIVE.to_string()),
        }
    }
}

impl ToUnsigned for i16 {
    type Output = u16;

    fn to_unsigned(self) -> Result<Self::Output, String> {
        match u16::try_from(self) {
            Ok(x) => Ok(x),
            Err(_) => Err(ERR_MESSAGE_NON_NEGATIVE.to_string()),
        }
    }
}

impl ToUnsigned for i32 {
    type Output = u32;

    fn to_unsigned(self) -> Result<Self::Output, String> {
        match u32::try_from(self) {
            Ok(x) => Ok(x),
            Err(_) => Err(ERR_MESSAGE_NON_NEGATIVE.to_string()),
        }
    }
}

impl ToUnsigned for i64 {
    type Output = u64;

    fn to_unsigned(self) -> Result<Self::Output, String> {
        match u64::try_from(self) {
            Ok(x) => Ok(x),
            Err(_) => Err(ERR_MESSAGE_NON_NEGATIVE.to_string()),
        }
    }
}

impl ToUnsigned for i128 {
    type Output = u128;

    fn to_unsigned(self) -> Result<Self::Output, String> {
        match u128::try_from(self) {
            Ok(x) => Ok(x),
            Err(_) => Err(ERR_MESSAGE_NON_NEGATIVE.to_string()),
        }
    }
}

impl ToUnsigned for isize {
    type Output = usize;

    fn to_unsigned(self) -> Result<Self::Output, String> {
        match usize::try_from(self) {
            Ok(x) => Ok(x),
            Err(_) => Err(ERR_MESSAGE_NON_NEGATIVE.to_string()),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn map_to_unsigned_maps_i8_when_called_with_zero_input() {
        // given
        let input: i8 = 0;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as u8);
    }

    #[test]
    fn map_to_unsigned_maps_i8_when_called_with_max_input() {
        // given
        let input: i8 = i8::MAX;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as u8);
    }

    #[test]
    fn map_to_unsigned_returns_err_for_i8_when_input_is_negative() {
        // given
        let input: i8 = -1;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ERR_MESSAGE_NON_NEGATIVE);
    }

    #[test]
    fn map_to_unsigned_maps_i16_when_called_with_zero_input() {
        // given
        let input: i16 = 0;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as u16);
    }

    #[test]
    fn map_to_unsigned_maps_i16_when_called_with_max_input() {
        // given
        let input: i16 = i16::MAX;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as u16);
    }

    #[test]
    fn map_to_unsigned_returns_err_for_i16_when_input_is_negative() {
        // given
        let input: i16 = -1;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ERR_MESSAGE_NON_NEGATIVE);
    }

    #[test]
    fn map_to_unsigned_maps_i32_when_called_with_zero_input() {
        // given
        let input: i32 = 0;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as u32);
    }

    #[test]
    fn map_to_unsigned_maps_i32_when_called_with_max_input() {
        // given
        let input: i32 = i32::MAX;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as u32);
    }

    #[test]
    fn map_to_unsigned_returns_err_for_i32_when_input_is_negative() {
        // given
        let input: i32 = -1;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ERR_MESSAGE_NON_NEGATIVE);
    }

    #[test]
    fn map_to_unsigned_maps_i64_when_called_with_zero_input() {
        // given
        let input: i64 = 0;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as u64);
    }

    #[test]
    fn map_to_unsigned_maps_i64_when_called_with_max_input() {
        // given
        let input: i64 = i64::MAX;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as u64);
    }

    #[test]
    fn map_to_unsigned_returns_err_for_i64_when_input_is_negative() {
        // given
        let input: i64 = -1;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ERR_MESSAGE_NON_NEGATIVE);
    }

    #[test]
    fn map_to_unsigned_maps_i128_when_called_with_zero_input() {
        // given
        let input: i128 = 0;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as u128);
    }

    #[test]
    fn map_to_unsigned_maps_i128_when_called_with_max_input() {
        // given
        let input: i128 = i128::MAX;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as u128);
    }

    #[test]
    fn map_to_unsigned_returns_err_for_i128_when_input_is_negative() {
        // given
        let input: i128 = -1;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ERR_MESSAGE_NON_NEGATIVE);
    }

    #[test]
    fn map_to_unsigned_maps_isize_when_called_with_zero_input() {
        // given
        let input: isize = 0;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as usize);
    }

    #[test]
    fn map_to_unsigned_maps_isize_when_called_with_max_input() {
        // given
        let input: isize = isize::MAX;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_ok());

        let output = result.unwrap();
        assert_eq!(output, input as usize);
    }

    #[test]
    fn map_to_unsigned_returns_err_for_isize_when_input_is_negative() {
        // given
        let input: isize = -1;

        // when
        let result = map_to_unsigned(input);

        // then
        assert!(result.is_err());
        assert_eq!(result.unwrap_err(), ERR_MESSAGE_NON_NEGATIVE);
    }
}
