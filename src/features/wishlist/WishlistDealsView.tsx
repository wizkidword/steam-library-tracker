import { useState } from "react";
import { ExternalLink } from "lucide-react";
import { GameCard, type GameCardMetric } from "../../components/GameCard";
import { GameDetailPanel, type GameDetailMetric } from "../../components/GameDetailPanel";
import { ViewModeToggle, type CardViewMode } from "../../components/ViewModeToggle";
import { formatMoney, formatPercent } from "../../lib/format";
import { sortDealsByBestPrice } from "../../lib/selectors";
import { getGameCoverUrl } from "../../lib/steam";
import type { WishlistDeal } from "../../types/domain";

interface WishlistDealsViewProps {
  deals: WishlistDeal[];
  isRefreshing: boolean;
  onRefresh: () => void;
}

export function WishlistDealsView({ deals, isRefreshing, onRefresh }: WishlistDealsViewProps) {
  const [viewMode, setViewMode] = useState<CardViewMode>("list");
  const [selectedAppId, setSelectedAppId] = useState<number | null>(null);
  const sortedDeals = sortDealsByBestPrice(deals);
  const selectedDeal = sortedDeals.find((deal) => deal.appId === selectedAppId) ?? null;

  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Wishlist Deals</h1>
          <p>US/USD, authorized stores only, sorted low to high.</p>
        </div>
        <div className="view-actions">
          <ViewModeToggle mode={viewMode} onModeChange={setViewMode} />
          <button aria-busy={isRefreshing} className="primary-button" disabled={isRefreshing} onClick={onRefresh} type="button">
            {isRefreshing ? "Refreshing..." : "Refresh prices"}
          </button>
        </div>
      </header>
      {sortedDeals.length === 0 ? (
        <div className="empty-state">No wishlist deals synced yet.</div>
      ) : (
        <div className={selectedDeal ? "game-browser" : "game-browser single"}>
          <div className={viewMode === "grid" ? "game-card-collection game-card-grid" : "game-card-collection game-card-list"} data-testid="wishlist-card-collection">
            {sortedDeals.map((deal) => (
              <GameCard
                appId={deal.appId}
                badges={getWishlistBadges(deal)}
                coverUrl={getGameCoverUrl(deal)}
                key={deal.appId}
                metrics={getWishlistCardMetrics(deal)}
                mode={viewMode}
                onSelect={() => setSelectedAppId(deal.appId)}
                selected={deal.appId === selectedAppId}
                title={deal.title}
              />
            ))}
          </div>
          {selectedDeal && (
            <GameDetailPanel
              extraAction={getDealAction(selectedDeal)}
              game={selectedDeal}
              metrics={getWishlistDetailMetrics(selectedDeal)}
              onClose={() => setSelectedAppId(null)}
            />
          )}
        </div>
      )}
    </div>
  );
}

function getWishlistCardMetrics(deal: WishlistDeal): GameCardMetric[] {
  return [
    { label: "Steam", value: formatMoney(deal.steamPrice) },
    { label: "Best", value: getBestPriceText(deal), tone: deal.alertState === "matched" ? "good" : undefined },
    { label: "Discount", value: formatPercent(deal.discountPercent), tone: deal.discountPercent > 0 ? "good" : "muted" },
  ];
}

function getWishlistDetailMetrics(deal: WishlistDeal): GameDetailMetric[] {
  return [
    { label: "Steam AppID", value: deal.appId },
    { label: "Steam price", value: formatMoney(deal.steamPrice) },
    { label: "Best price", value: getBestPriceText(deal) },
    { label: "Discount", value: formatPercent(deal.discountPercent) },
    { label: "History", value: deal.isNewHistoricalLow ? "New low" : "Tracked" },
    { label: "Target", value: formatMoney(deal.targetPrice) },
    { label: "Alert", value: deal.alertState },
    { label: "Last refreshed", value: deal.lastRefreshedIso ?? "-" },
  ];
}

function getWishlistBadges(deal: WishlistDeal): string[] {
  return [deal.isNewHistoricalLow ? "New low" : null, deal.alertState === "matched" ? "Alert matched" : null].filter((badge): badge is string => Boolean(badge));
}

function getBestPriceText(deal: WishlistDeal): string {
  const store = deal.bestStore ? ` ${deal.bestStore}` : "";
  return `${formatMoney(deal.bestPrice)}${store}`;
}

function getDealAction(deal: WishlistDeal) {
  if (!deal.bestStoreUrl) {
    return null;
  }

  return (
    <a className="secondary-link-button" href={deal.bestStoreUrl} rel="noreferrer" target="_blank">
      <ExternalLink size={16} />
      <span>Open best deal</span>
    </a>
  );
}
