import { describe, expect, it } from "vitest";
import { formatMoney, formatPlaytime, formatPercent } from "./format";

describe("formatMoney", () => {
  it("formats USD cents", () => {
    expect(formatMoney({ amountCents: 999, currency: "USD" })).toBe("$9.99");
  });

  it("returns a hyphen for missing money", () => {
    expect(formatMoney(null)).toBe("-");
  });
});

describe("formatPlaytime", () => {
  it("labels zero minutes as unplayed", () => {
    expect(formatPlaytime(0)).toBe("Unplayed");
  });

  it("formats hours and minutes", () => {
    expect(formatPlaytime(135)).toBe("2h 15m");
  });

  it("formats minutes without hours", () => {
    expect(formatPlaytime(45)).toBe("45m");
  });

  it("formats exact hours without minutes", () => {
    expect(formatPlaytime(120)).toBe("2h");
  });
});

describe("formatPercent", () => {
  it("formats whole-number percentages", () => {
    expect(formatPercent(75)).toBe("75%");
  });
});
