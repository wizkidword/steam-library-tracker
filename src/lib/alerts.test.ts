import { describe, expect, it } from "vitest";
import type { WishlistDeal } from "../types/domain";
import { evaluateDealAlert } from "./alerts";

const baseDeal: WishlistDeal = {
  appId: 10,
  title: "Alert Test",
  steamPrice: { amountCents: 1999, currency: "USD" },
  bestPrice: { amountCents: 1499, currency: "USD" },
  bestStore: "Steam",
  bestStoreUrl: "https://store.steampowered.com/app/10",
  priceOptions: [],
  discountPercent: 25,
  historicalLow: { amountCents: 1299, currency: "USD" },
  isNewHistoricalLow: false,
  targetPrice: null,
  alertState: "watching",
  lastRefreshedIso: "2026-06-11T20:21:00.000Z",
};

describe("evaluateDealAlert", () => {
  it("matches a global discount threshold", () => {
    expect(evaluateDealAlert({ ...baseDeal, discountPercent: 50 }, { globalDiscountPercent: 50 })).toEqual({
      matched: true,
      reason: "50% off",
    });
  });

  it("matches a per-game target price", () => {
    expect(
      evaluateDealAlert(
        { ...baseDeal, bestPrice: { amountCents: 999, currency: "USD" }, targetPrice: { amountCents: 1000, currency: "USD" } },
        { globalDiscountPercent: 50 },
      ),
    ).toEqual({
      matched: true,
      reason: "Target price met",
    });
  });

  it("matches a new historical low when target price and discount miss", () => {
    expect(evaluateDealAlert({ ...baseDeal, isNewHistoricalLow: true }, { globalDiscountPercent: 50 })).toEqual({
      matched: true,
      reason: "New historical low",
    });
  });

  it("prioritizes target price over discount threshold", () => {
    expect(
      evaluateDealAlert(
        { ...baseDeal, bestPrice: { amountCents: 999, currency: "USD" }, discountPercent: 50, targetPrice: { amountCents: 1000, currency: "USD" } },
        { globalDiscountPercent: 50 },
      ),
    ).toEqual({
      matched: true,
      reason: "Target price met",
    });
  });

  it("prioritizes discount threshold over new historical low", () => {
    expect(evaluateDealAlert({ ...baseDeal, discountPercent: 50, isNewHistoricalLow: true }, { globalDiscountPercent: 50 })).toEqual({
      matched: true,
      reason: "50% off",
    });
  });

  it("does not match when price and discount miss the rules", () => {
    expect(evaluateDealAlert(baseDeal, { globalDiscountPercent: 50 })).toEqual({
      matched: false,
      reason: "No alert",
    });
  });
});
