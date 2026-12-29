pub fn generate_multiple<F>(gen_fn: &F, amount: i32) -> Result<Vec<String>, String>
where
    F: Fn() -> Result<String, String>,
{
    if amount < 1 {
        return Err("Amount must be greater than 0".to_owned());
    }

    let mut results: Vec<String> = Vec::with_capacity(amount as usize);
    for _ in 0..amount {
        results.push(gen_fn()?);
    }
    Ok(results)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn generate_multiple_returns_vector_of_correct_length_when_amount_is_one() {
        // given
        let test_fn: fn() -> Result<String, String> = test_function;
        let call_amount = 1;

        // when
        let result = generate_multiple(&test_fn, call_amount);

        // then
        assert!(result.is_ok());
        let result_vec = result.unwrap();
        assert_eq!(result_vec.len(), call_amount as usize);
    }

    #[test]
    fn generate_multiple_returns_vector_of_correct_length_when_amount_is_greater_than_one() {
        // given
        let test_fn: fn() -> Result<String, String> = test_function;
        let call_amount = 11;

        // when
        let result = generate_multiple(&test_fn, call_amount);

        // then
        assert!(result.is_ok());
        let result_vec = result.unwrap();
        assert_eq!(result_vec.len(), call_amount as usize);
    }

    #[test]
    fn generate_multiple_panics_when_amount_is_zero() {
        // given
        let test_fn: fn() -> Result<String, String> = test_function;
        let expected_err_msg = "Amount must be greater than 0";
        let call_amount = 0;

        // when
        let result = generate_multiple(&test_fn, call_amount);

        // then
        assert_eq!(result, Err(expected_err_msg.to_owned()));
    }

    #[test]
    fn generate_multiple_panics_when_amount_is_negative() {
        // given
        let test_fn: fn() -> Result<String, String> = test_function;
        let expected_err_msg = "Amount must be greater than 0";
        let call_amount = -1;

        // when
        let result = generate_multiple(&test_fn, call_amount);

        // then
        assert_eq!(result, Err(expected_err_msg.to_owned()));
    }

    fn test_function() -> Result<String, String> {
        Ok("test".to_owned())
    }
}
