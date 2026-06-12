import { describe, expect, it } from "vitest";
import { seedLibraryGames, seedWishlistDeals } from "../data/seed";
import type { WishlistDeal } from "../types/domain";
import { getLibrarySummary, getUnplayedGames, sortDealsByBestPrice } from "./selectors";

const createDeal = (overrides: Partial<WishlistDeal>): WishlistDeal => ({
  appId: 10,
  title: "Selector Test",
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
  ...overrides,
});

describe("sortDealsByBestPrice", () => {
  it("sorts wishlist deals low to high by best available price", () => {
    const sorted = sortDealsByBestPrice(seedWishlistDeals);
    expect(sorted.map((deal) => deal.appId)).toEqual([111111, 222222]);
  });

  it("uses Steam price when best price is missing", () => {
    const sorted = sortDealsByBestPrice([
      createDeal({ appId: 1, bestPrice: null, steamPrice: { amountCents: 500, currency: "USD" } }),
      createDeal({ appId: 2, bestPrice: { amountCents: 700, currency: "USD" } }),
    ]);

    expect(sorted.map((deal) => deal.appId)).toEqual([1, 2]);
  });

  it("sorts deals with no available price last", () => {
    const sorted = sortDealsByBestPrice([
      createDeal({ appId: 1, bestPrice: null, steamPrice: null }),
      createDeal({ appId: 2, bestPrice: { amountCents: 700, currency: "USD" } }),
    ]);

    expect(sorted.map((deal) => deal.appId)).toEqual([2, 1]);
  });

  it("does not mutate the input array", () => {
    const deals = [
      createDeal({ appId: 1, bestPrice: { amountCents: 700, currency: "USD" } }),
      createDeal({ appId: 2, bestPrice: { amountCents: 500, currency: "USD" } }),
    ];

    const sorted = sortDealsByBestPrice(deals);

    expect(sorted.map((deal) => deal.appId)).toEqual([2, 1]);
    expect(deals.map((deal) => deal.appId)).toEqual([1, 2]);
  });
});

describe("getUnplayedGames", () => {
  it("returns only games with exactly zero minutes played", () => {
    expect(getUnplayedGames(seedLibraryGames).map((game) => game.appId)).toEqual([111111]);
  });
});

describe("getLibrarySummary", () => {
  it("counts total and unplayed games", () => {
    expect(getLibrarySummary(seedLibraryGames)).toEqual({
      totalGames: 2,
      unplayedGames: 1,
      playedGames: 1,
    });
  });
});
