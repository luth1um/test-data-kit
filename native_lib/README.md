# `test_data_kit`: A Generator for Random Test Data

This library contains generators for test data requiring checksums and/or specific formats (e.g., IBAN).

The generated data satisfies properties that can be validated offline (like checksums, length, format, etc.).
Apart from that, the data is generated randomly, such that overlaps with real-world data are purely coincidental.

There changelog is available [here](../CHANGELOG.md).

## Available Functions

This is an overview on generator functions that this library provides.
For details and examples for each of these functions, check the docs of the specific function.

| Function                       | Description                                                      |
| ------------------------------ | ---------------------------------------------------------------- |
| `random_bic`                   | Generates a random BIC for the specified country                 |
| `random_bic_multiple`          | Generates a vector of random BICs for the specified country      |
| `random_bic_for_code`          | Generates a random BIC for the specified country code            |
| `random_bic_for_code_multiple` | Generates a vector of random BICs for the specified country code |
| `random_iban`                  | Generates a random IBAN for the specified country                |
| `random_iban_multiple`         | Generates a vector of random IBANs for the specified country     |

## Features

This library includes the optional feature `wasm_js`.
Currently, this feature is only used to activate `wasm_js` of the [`getrandom`](https://crates.io/crates/getrandom) dependency.
This activates support of [WASI](https://github.com/WebAssembly/WASI) and [Emscripten](https://emscripten.org) targets.
You should only activate this feature if you have these targets.
Otherwise, you might break non-web WASM builds or get a bloated `Cargo.lock`.

## License

Licensed under either of

- Apache License, Version 2.0 ([LICENSE-APACHE](LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.

## Contribution

Unless you explicitly state otherwise, any contribution intentionally submitted for inclusion in the work by you, as defined in the Apache-2.0 license, shall be dual licensed as above, without any additional terms or conditions.

## Links

- [Source code on GitHub](https://github.com/luth1um/test-data-kit)
- [wasm package on npmjs.com](https://www.npmjs.com/package/test-data-kit)
