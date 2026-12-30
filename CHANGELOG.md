# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.1.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## Unreleased

## [0.4.1](https://github.com/luth1um/test-data-kit/compare/v0.4.0...v0.4.1) - 2026-12-30

### Other

- This is the first release where a Rust library is published in addition to the wasm module.

## [0.4.0](https://github.com/luth1um/test-data-kit/compare/v0.3.1...v0.4.0) - 2026-12-30

### Added

- Introduced BIC generators.
- New IBAN generators: Liechtenstein, Lithuania, Luxembourg, Moldova, Romania, Russia, Switzerland, Vatican City.

### Other

- Updated dependencies.

## [0.3.1](https://github.com/luth1um/test-data-kit/compare/v0.3.0...v0.3.1) - 2026-12-06

### Other

- With this release, the source code was restructured. However, there should not be any changes to the external API.

## [0.3.0](https://github.com/luth1um/test-data-kit/compare/v0.2.0...v0.3.0) - 2026-12-06

### Changes

- BREAKING: The wasm output target was changed from `bundler` to `web`.
  As a result, initialization of the wasm module must now be done with an extra function call in many cases.
  See the README for more details.

### Other

- Updated dependencies.

## [0.2.0](https://github.com/luth1um/test-data-kit/compare/v0.1.0...v0.2.0) - 2026-11-29

### Added

- New IBAN generators: Andorra, Austria, Croatia, Greece, Ireland.

### Other

- Updated dependencies.

## [0.1.0](https://github.com/luth1um/test-data-kit/compare/e8b4d429ceea81359936967b3276b79c54ecef85...v0.1.0) - 2026-11-22

### Added

- Introduced IBAN generators for Germany and Iceland.

### Other

- Currently, this library is only published as wasm module.
