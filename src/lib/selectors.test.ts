import { describe, expect, it } from "vitest";
import { seedLibraryGames, seedWishlistDeals } from "../data/seed";
import { getLibrarySummary, getUnplayedGames, sortDealsByBestPrice } from "./selectors";

describe("sortDealsByBestPrice", () => {
  it("sorts wishlist deals low to high by best available price", () => {
    const sorted = sortDealsByBestPrice(seedWishlistDeals);
    expect(sorted.map((deal) => deal.appId)).toEqual([111111, 222222]);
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
