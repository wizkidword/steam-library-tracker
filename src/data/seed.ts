import type { LibraryGame, SyncRun, WishlistDeal } from "../types/domain";

export const seedWishlistDeals: WishlistDeal[] = [
  {
    appId: 111111,
    title: "Example Strategy Game",
    steamPrice: { amountCents: 1499, currency: "USD" },
    bestPrice: { amountCents: 999, currency: "USD" },
    bestStore: "Fanatical",
    bestStoreUrl: "https://example.com/deal/strategy",
    priceOptions: [
      {
        store: "Steam",
        price: { amountCents: 1499, currency: "USD" },
        url: "https://store.steampowered.com/app/111111/",
        discountPercent: 33,
        isSteam: true,
      },
      {
        store: "Fanatical",
        price: { amountCents: 999, currency: "USD" },
        url: "https://example.com/deal/strategy",
        discountPercent: 33,
        isSteam: false,
      },
    ],
    discountPercent: 33,
    historicalLow: { amountCents: 899, currency: "USD" },
    isNewHistoricalLow: false,
    targetPrice: { amountCents: 1000, currency: "USD" },
    alertState: "matched",
    lastRefreshedIso: "2026-06-11T20:21:00.000Z",
  },
  {
    appId: 222222,
    title: "Example RPG",
    steamPrice: { amountCents: 2999, currency: "USD" },
    bestPrice: { amountCents: 2999, currency: "USD" },
    bestStore: "Steam",
    bestStoreUrl: "https://store.steampowered.com/app/222222",
    priceOptions: [
      {
        store: "Steam",
        price: { amountCents: 2999, currency: "USD" },
        url: "https://store.steampowered.com/app/222222/",
        discountPercent: 0,
        isSteam: true,
      },
    ],
    discountPercent: 0,
    historicalLow: { amountCents: 2999, currency: "USD" },
    isNewHistoricalLow: true,
    targetPrice: null,
    alertState: "watching",
    lastRefreshedIso: "2026-06-11T20:21:00.000Z",
  },
];

export const seedLibraryGames: LibraryGame[] = [
  {
    appId: 111111,
    title: "Example Strategy Game",
    playtimeForeverMinutes: 0,
    achievementUnlocked: 0,
    achievementTotal: 80,
    lastSyncedIso: "2026-06-11T20:21:00.000Z",
  },
  {
    appId: 333333,
    title: "Example Builder",
    playtimeForeverMinutes: 1320,
    achievementUnlocked: 12,
    achievementTotal: 48,
    lastSyncedIso: "2026-06-11T20:21:00.000Z",
  },
];

export const seedSyncRuns: SyncRun[] = [
  {
    id: 1,
    startedAtIso: "2026-06-11T20:21:00.000Z",
    finishedAtIso: "2026-06-11T20:21:18.000Z",
    status: "success",
    message: "Seed refresh complete",
  },
];
