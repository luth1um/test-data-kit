import { describe, it, expect } from "vitest";

import { IBAN_COUNTRY, randomIban, randomIbanMultiple } from "../../pkg";

const IBAN_MIN_LENGTH = 15; // shortest IBAN: Norway
const IBAN_MAX_LENTH = 33; // longest IBAN: Russia
const SUPPORTED_IBAN_COUNTRIES = Object.values(IBAN_COUNTRY).filter(
  (value): value is IBAN_COUNTRY => typeof value === "number",
);

describe("The IBAN generator", () => {
  it("should have a country enum with the expected number of countries", () => {
    // given
    const countries = Object.values(IBAN_COUNTRY).filter((value): value is IBAN_COUNTRY => typeof value === "string");

    // when / then
    expect(countries).toHaveLength(3);
  });

  for (const country of SUPPORTED_IBAN_COUNTRIES) {
    it(`should generate an IBAN when the selected country is ${IBAN_COUNTRY[country]}`, () => {
      // when
      const result = randomIban(country);

      // then
      expect(result.length).toBeGreaterThanOrEqual(IBAN_MIN_LENGTH);
      expect(result.length).toBeLessThanOrEqual(IBAN_MAX_LENTH);
    });

    it(`should generate an IBAN array when the selected country is ${IBAN_COUNTRY[country]}`, () => {
      // when
      const result = randomIbanMultiple(country, 2);

      // then
      expect(result.length).toBeGreaterThan(0);
      result.forEach((iban) => {
        expect(iban.length).toBeGreaterThanOrEqual(IBAN_MIN_LENGTH);
        expect(iban.length).toBeLessThanOrEqual(IBAN_MAX_LENTH);
      });
    });
  }
});
