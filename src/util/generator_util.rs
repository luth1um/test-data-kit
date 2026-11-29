pub fn generate_multiple(
    gen_fn: &fn() -> Result<String, String>,
    amount: i32,
) -> Result<Vec<String>, String> {
    // TODO: write tests
    if amount < 1 {
        return Err("Amount must be greater than 0".to_owned());
    }

    let mut results: Vec<String> = Vec::with_capacity(amount as usize);
    for _ in 0..amount {
        results.push(gen_fn()?);
    }
    Ok(results)
}
