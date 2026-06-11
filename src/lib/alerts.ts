import type { WishlistDeal } from "../types/domain";

export interface AlertSettings {
  globalDiscountPercent: number;
}

export interface AlertEvaluation {
  matched: boolean;
  reason: string;
}

export function evaluateDealAlert(deal: WishlistDeal, settings: AlertSettings): AlertEvaluation {
  if (deal.targetPrice && deal.bestPrice && deal.bestPrice.amountCents <= deal.targetPrice.amountCents) {
    return { matched: true, reason: "Target price met" };
  }

  if (deal.discountPercent >= settings.globalDiscountPercent) {
    return { matched: true, reason: `${Math.round(deal.discountPercent)}% off` };
  }

  if (deal.isNewHistoricalLow) {
    return { matched: true, reason: "New historical low" };
  }

  return { matched: false, reason: "No alert" };
}
