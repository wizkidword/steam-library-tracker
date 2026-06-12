import { useState } from "react";
import { ExternalLink } from "lucide-react";
import { GameCard, type GameCardMetric } from "../../components/GameCard";
import { GameDetailPanel, type GameDetailMetric } from "../../components/GameDetailPanel";
import { ViewModeToggle, type CardViewMode } from "../../components/ViewModeToggle";
import { formatMoney, formatPercent } from "../../lib/format";
import { sortDealsByBestPrice } from "../../lib/selectors";
import { getGameCoverUrl, getSteamStoreUrl, openWebPage } from "../../lib/steam";
import type { PriceOption, WishlistDeal } from "../../types/domain";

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
              game={selectedDeal}
              metrics={getWishlistDetailMetrics(selectedDeal)}
              onClose={() => setSelectedAppId(null)}
            >
              <PriceOfferList deal={selectedDeal} />
            </GameDetailPanel>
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

function PriceOfferList({ deal }: { deal: WishlistDeal }) {
  const offers = getPriceOptions(deal);
  if (offers.length === 0) {
    return null;
  }

  return (
    <section className="price-offer-list" aria-labelledby="current-prices-heading">
      <h4 id="current-prices-heading">Current prices</h4>
      <div className="price-offer-items">
        {offers.map((offer) => (
          <a
            className={offer.isSteam ? "price-offer-item steam" : "price-offer-item"}
            href={offer.url ?? "#"}
            key={`${offer.store}-${offer.url ?? offer.price.amountCents}`}
            onClick={(event) => {
              if (!offer.url) {
                event.preventDefault();
                return;
              }
              event.preventDefault();
              void openWebPage(offer.url, `${offer.store} deal`, `${deal.appId}-${offer.store}-${offer.url}`);
            }}
            rel="noreferrer"
            target="_blank"
            aria-label={`Open ${offer.store} deal`}
          >
            <span className="price-offer-store">
              <strong>{offer.store}</strong>
              {offer.isSteam && <span>Default</span>}
            </span>
            <span className="price-offer-price">
              <strong>{formatMoney(offer.price)}</strong>
              <span>{formatPercent(offer.discountPercent)}</span>
            </span>
            <ExternalLink size={15} />
          </a>
        ))}
      </div>
    </section>
  );
}

function getPriceOptions(deal: WishlistDeal): PriceOption[] {
  if (deal.priceOptions.length > 0) {
    return [...deal.priceOptions].sort(priceOptionSort);
  }

  const options: PriceOption[] = [];
  if (deal.steamPrice) {
    options.push({
      store: "Steam",
      price: deal.steamPrice,
      url: getSteamStoreUrl(deal.appId),
      discountPercent: 0,
      isSteam: true,
    });
  }

  if (deal.bestPrice && deal.bestStore) {
    const isSteam = deal.bestStore.toLowerCase() === "steam";
    if (!isSteam || !options.some((option) => option.isSteam)) {
      options.push({
        store: deal.bestStore,
        price: deal.bestPrice,
        url: deal.bestStoreUrl,
        discountPercent: deal.discountPercent,
        isSteam,
      });
    }
  }

  return options.sort(priceOptionSort);
}

function priceOptionSort(left: PriceOption, right: PriceOption) {
  if (left.isSteam !== right.isSteam) {
    return left.isSteam ? -1 : 1;
  }
  return left.price.amountCents - right.price.amountCents || left.store.localeCompare(right.store);
}
