import { describe, expect, it } from "vitest";

import { BicCountry, randomBic, randomBicForCode, randomBicForCodeMultiple, randomBicMultiple } from "../../pkg";

const SUPPORTED_BIC_COUNTRIES = Object.values(BicCountry).filter(
  (value): value is BicCountry => typeof value === "number",
);

describe("The BIC generator for BicCountries", () => {
  it("should have a country enum with the expected number of countries", () => {
    // when / then
    expect(SUPPORTED_BIC_COUNTRIES).toHaveLength(37);
  });

  it("should throw an error when the specified amount is negative", () => {
    // given
    const amount = -1;

    // when / then
    expect(() => randomBicMultiple(BicCountry.BELGIUM, amount)).toThrow("Input must be non-negative");
  });

  it("should throw an error when the specified amount is zero", () => {
    // given
    const amount = 0;

    // when / then
    expect(() => randomBicMultiple(BicCountry.BELGIUM, amount)).toThrow("Amount must be greater than 0");
  });

  for (const country of SUPPORTED_BIC_COUNTRIES) {
    it(`should generate a BIC when the selected country is ${BicCountry[country]}`, () => {
      // when
      const bic = randomBic(country);

      // then
      const hasLength8Or11 = bic.length === 8 || bic.length === 11;
      expect(hasLength8Or11, `${bic} should have length 8 or 11`).toBe(true);
    });

    it(`should generate random values when the selected country is ${BicCountry[country]}`, () => {
      // when
      const result1 = randomBic(country);
      const result2 = randomBic(country);

      // then
      expect(result1).not.toEqual(result2);
    });

    it(`should generate a BIC array when the selected country is ${BicCountry[country]}`, () => {
      // given
      const amount = 5;

      // when
      const results = randomBicMultiple(country, amount);

      // then
      expect(results).toHaveLength(amount);
      results.forEach((bic) => {
        const hasLength8Or11 = bic.length === 8 || bic.length === 11;
        expect(hasLength8Or11, `${bic} should have length 8 or 11`).toBe(true);
      });
    });

    it(`should generate a BIC array with random values when the selected country is ${BicCountry[country]}`, () => {
      // given
      const amount = 2;

      // when
      const results = randomBicMultiple(country, amount);

      // then
      expect(results).toHaveLength(amount);
      expect(results[0]).not.toEqual(results[1]);
    });
  }
});

describe("The BIC generator for country codes", () => {
  it("should generate a BIC with the specified country code when called", () => {
    // given
    const countryCode = "XY";

    // when
    const bic = randomBicForCode(countryCode);

    // then
    const hasLength8Or11 = bic.length === 8 || bic.length === 11;
    expect(hasLength8Or11, `${bic} should have length 8 or 11`).toBe(true);

    const bicCountry = bic.substring(4, 6);
    expect(bicCountry).toBe(countryCode);
  });

  it("should generate random values when called", () => {
    // given
    const countryCode = "AB";

    // when
    const result1 = randomBicForCode(countryCode);
    const result2 = randomBicForCode(countryCode);

    // then
    expect(result1).not.toEqual(result2);
  });

  it("should generate an array of BICs with the specified country code when called", () => {
    // given
    const amount = 5;
    const countryCode = "CD";

    // when
    const results = randomBicForCodeMultiple(countryCode, amount);

    // then
    expect(results).toHaveLength(amount);
    results.forEach((bic) => {
      const hasLength8Or11 = bic.length === 8 || bic.length === 11;
      expect(hasLength8Or11, `${bic} should have length 8 or 11`).toBe(true);

      const bicCountry = bic.substring(4, 6);
      expect(bicCountry).toBe(countryCode);
    });
  });

  it("should generate an array of random values when called", () => {
    // given
    const amount = 2;
    const countryCode = "LM";

    // when
    const results = randomBicForCodeMultiple(countryCode, amount);

    // then
    expect(results).toHaveLength(amount);
    expect(results[0]).not.toEqual(results[1]);
  });

  it("should throw an error when the specified amount is negative", () => {
    // given
    const amount = -1;
    const countryCode = "YZ";

    // when / then
    expect(() => randomBicForCodeMultiple(countryCode, amount)).toThrow("Input must be non-negative");
  });

  it("should throw an error when the specified amount is zero", () => {
    // given
    const amount = 0;
    const countryCode = "YZ";

    // when / then
    expect(() => randomBicForCodeMultiple(countryCode, amount)).toThrow("Amount must be greater than 0");
  });
});
