import { FormEvent, useMemo, useState } from "react";
import { Search } from "lucide-react";
import { GameCard, type GameCardMetric } from "../../components/GameCard";
import { GameDetailPanel, type GameDetailMetric } from "../../components/GameDetailPanel";
import { PriceOfferList } from "../../components/PriceOfferList";
import { ViewModeToggle, type CardViewMode } from "../../components/ViewModeToggle";
import { searchSteamDeals } from "../../lib/api";
import { formatMoney, formatPercent } from "../../lib/format";
import { sortDealsByBestPrice } from "../../lib/selectors";
import { getGameCoverUrl } from "../../lib/steam";
import type { WishlistDeal } from "../../types/domain";

type SearchStatus = "idle" | "loading" | "ready" | "error";

export function GameSearchView() {
  const [query, setQuery] = useState("");
  const [lastQuery, setLastQuery] = useState("");
  const [results, setResults] = useState<WishlistDeal[]>([]);
  const [status, setStatus] = useState<SearchStatus>("idle");
  const [error, setError] = useState<string | null>(null);
  const [viewMode, setViewMode] = useState<CardViewMode>("list");
  const [selectedAppId, setSelectedAppId] = useState<number | null>(null);
  const sortedResults = useMemo(() => sortDealsByBestPrice(results), [results]);
  const selectedDeal = sortedResults.find((deal) => deal.appId === selectedAppId) ?? null;
  const canSearch = query.trim().length >= 2 && status !== "loading";

  async function handleSubmit(event: FormEvent<HTMLFormElement>) {
    event.preventDefault();
    const nextQuery = query.trim();
    if (nextQuery.length < 2) {
      return;
    }

    setStatus("loading");
    setError(null);
    setSelectedAppId(null);

    try {
      const deals = await searchSteamDeals(nextQuery);
      setResults(deals);
      setLastQuery(nextQuery);
      setStatus("ready");
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : "Unable to search Steam games");
      setStatus("error");
    }
  }

  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Game Search</h1>
          <p>Steam catalog results with current US/USD store comparisons.</p>
        </div>
        <div className="view-actions">
          <ViewModeToggle mode={viewMode} onModeChange={setViewMode} />
        </div>
      </header>

      <form className="search-panel" onSubmit={handleSubmit}>
        <label htmlFor="steam-game-search">Steam game search</label>
        <div className="search-row">
          <input
            autoComplete="off"
            id="steam-game-search"
            onChange={(event) => setQuery(event.target.value)}
            placeholder="Hades, Balatro, Elden Ring"
            type="search"
            value={query}
          />
          <button aria-busy={status === "loading"} className="primary-button" disabled={!canSearch} type="submit">
            <Search size={16} />
            <span>{status === "loading" ? "Searching..." : "Search"}</span>
          </button>
        </div>
      </form>

      {status === "error" && <div className="status-banner error">{error}</div>}

      {status === "idle" && <div className="empty-state">No search run yet.</div>}
      {status === "ready" && sortedResults.length === 0 && <div className="empty-state">No Steam games found for {lastQuery}.</div>}
      {sortedResults.length > 0 && (
        <>
          <p className="search-summary">
            {sortedResults.length} {sortedResults.length === 1 ? "result" : "results"} for {lastQuery}
          </p>
          <div className={selectedDeal ? "game-browser" : "game-browser single"}>
            <div className={viewMode === "grid" ? "game-card-collection game-card-grid" : "game-card-collection game-card-list"} data-testid="search-card-collection">
              {sortedResults.map((deal) => (
                <GameCard
                  appId={deal.appId}
                  badges={getSearchBadges(deal)}
                  coverUrl={getGameCoverUrl(deal)}
                  key={deal.appId}
                  metrics={getSearchCardMetrics(deal)}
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
                metrics={getSearchDetailMetrics(selectedDeal)}
                onClose={() => setSelectedAppId(null)}
              >
                <PriceOfferList deal={selectedDeal} />
              </GameDetailPanel>
            )}
          </div>
        </>
      )}
    </div>
  );
}

function getSearchCardMetrics(deal: WishlistDeal): GameCardMetric[] {
  return [
    { label: "Steam", value: formatMoney(deal.steamPrice) },
    { label: "Best", value: getBestPriceText(deal), tone: deal.bestPrice ? "good" : "muted" },
    { label: "Discount", value: formatPercent(deal.discountPercent), tone: deal.discountPercent > 0 ? "good" : "muted" },
  ];
}

function getSearchDetailMetrics(deal: WishlistDeal): GameDetailMetric[] {
  return [
    { label: "Steam AppID", value: deal.appId },
    { label: "Steam price", value: formatMoney(deal.steamPrice) },
    { label: "Best price", value: getBestPriceText(deal) },
    { label: "Discount", value: formatPercent(deal.discountPercent) },
    { label: "Historical low", value: formatMoney(deal.historicalLow) },
    { label: "Last checked", value: deal.lastRefreshedIso ?? "-" },
  ];
}

function getSearchBadges(deal: WishlistDeal): string[] {
  return [deal.isNewHistoricalLow ? "New low" : null, deal.bestStore && deal.bestStore !== "Steam" ? deal.bestStore : null].filter(
    (badge): badge is string => Boolean(badge),
  );
}

function getBestPriceText(deal: WishlistDeal): string {
  const store = deal.bestStore ? ` ${deal.bestStore}` : "";
  return `${formatMoney(deal.bestPrice)}${store}`;
}
