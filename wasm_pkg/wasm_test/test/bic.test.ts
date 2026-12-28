import { describe, expect, it } from "vitest";

import { BicCountry } from "../../pkg";

const SUPPORTED_BIC_COUNTRIES = Object.values(BicCountry).filter(
  (value): value is BicCountry => typeof value === "number",
);

describe("The BIC generator for BicCountries", () => {
  it("should have a country enum with the expected number of countries", () => {
    // when / then
    expect(SUPPORTED_BIC_COUNTRIES).toHaveLength(37);
  });

  it("should throw an error when the specified amount is non-positive", () => {
    // TODO: implement (test 0 and -1)
  });

  for (const country of SUPPORTED_BIC_COUNTRIES) {
    it(`should generate a BIC when the selected country is ${BicCountry[country]}`, () => {
      // TODO: implement
    });

    it(`should generate random values when the selected country is ${BicCountry[country]}`, () => {
      // TODO: implement
    });

    it(`should generate a BIC array when the selected country is ${BicCountry[country]}`, () => {
      // TODO: implement
    });

    it(`should generate a BIC array with random values when the selected country is ${BicCountry[country]}`, () => {
      // TODO: implement
    });
  }
});

describe("The BIC generator for country codes", () => {
  it("should generate a BIC with the specified country code when called", () => {
    // TODO: implement
  });

  it("should generate random values when called", () => {
    // TODO: implement
  });

  it("should generate an array of BICs with the specified country code when called", () => {
    // TODO: implement
  });

  it("should generate an array of random values when called", () => {
    // TODO: implement
  });

  it("should throw an error when the specified amount is non-positive", () => {
    // TODO: implement (test 0 and -1)
  });
});
