import { describe, it, expect } from "vitest";

import { IbanCountry, randomIban, randomIbanMultiple } from "../../pkg";

const IBAN_MIN_LENGTH = 15; // shortest IBAN: Norway
const IBAN_MAX_LENTH = 33; // longest IBAN: Russia
const SUPPORTED_IBAN_COUNTRIES = Object.values(IbanCountry).filter(
  (value): value is IbanCountry => typeof value === "number",
);

describe("The IBAN generator", () => {
  it("should have a country enum with the expected number of countries", () => {
    // when / then
    expect(SUPPORTED_IBAN_COUNTRIES).toHaveLength(17);
  });

  it("should throw an error when the specified amount is negative", () => {
    // given
    const amount = -1;
    const ibanFn = () => randomIbanMultiple(IbanCountry.ICELAND, amount);

    // when / then
    expect(ibanFn).toThrow("Input must be non-negative");
  });

  it("should throw an error when the specified amount is zero", () => {
    // given
    const amount = 0;
    const ibanFn = () => randomIbanMultiple(IbanCountry.ICELAND, amount);

    // when / then
    expect(ibanFn).toThrow("Amount must be greater than 0");
  });

  for (const country of SUPPORTED_IBAN_COUNTRIES) {
    it(`should generate an IBAN when the selected country is ${IbanCountry[country]}`, () => {
      // when
      const result = randomIban(country);

      // then
      expect(result.length).toBeGreaterThanOrEqual(IBAN_MIN_LENGTH);
      expect(result.length).toBeLessThanOrEqual(IBAN_MAX_LENTH);
    });

    it(`should generate random values when the selected country is ${IbanCountry[country]}`, () => {
      // when
      const result1 = randomIban(country);
      const result2 = randomIban(country);

      // then
      expect(result1).not.toEqual(result2);
    });

    it(`should generate an IBAN array when the selected country is ${IbanCountry[country]}`, () => {
      // given
      const amount = 5;

      // when
      const result = randomIbanMultiple(country, amount);

      // then
      expect(result.length).toEqual(amount);
      result.forEach((iban) => {
        expect(iban.length).toBeGreaterThanOrEqual(IBAN_MIN_LENGTH);
        expect(iban.length).toBeLessThanOrEqual(IBAN_MAX_LENTH);
      });
    });

    it(`should generate an IBAN array with random results when the selected country is ${IbanCountry[country]}`, () => {
      // given
      const amount = 2;

      // when
      const result = randomIbanMultiple(country, amount);

      // then
      expect(result).toHaveLength(amount);
      expect(result[0]).not.toEqual(result[1]);
    });
  }
});
