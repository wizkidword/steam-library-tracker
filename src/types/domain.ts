export type CurrencyCode = "USD";

export type ProviderStatus = "idle" | "syncing" | "ok" | "partial" | "error";

export interface Money {
  amountCents: number;
  currency: CurrencyCode;
}

export interface PriceOption {
  store: string;
  price: Money;
  url: string | null;
  discountPercent: number;
  isSteam: boolean;
}

export interface GameSummary {
  appId: number;
  title: string;
  capsuleUrl?: string;
}

export interface WishlistDeal extends GameSummary {
  steamPrice: Money | null;
  bestPrice: Money | null;
  bestStore: string | null;
  bestStoreUrl: string | null;
  priceOptions: PriceOption[];
  discountPercent: number;
  historicalLow: Money | null;
  isNewHistoricalLow: boolean;
  targetPrice: Money | null;
  alertState: "none" | "watching" | "matched";
  lastRefreshedIso: string | null;
}

export interface LibraryGame extends GameSummary {
  playtimeForeverMinutes: number;
  achievementUnlocked: number | null;
  achievementTotal: number | null;
  lastSyncedIso: string | null;
}

export interface SyncRun {
  id: number;
  startedAtIso: string;
  finishedAtIso: string | null;
  status: "success" | "partial" | "failed";
  message: string;
}
