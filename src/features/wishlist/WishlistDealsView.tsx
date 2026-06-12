import { DataTable } from "../../components/DataTable";
import { formatMoney, formatPercent } from "../../lib/format";
import { sortDealsByBestPrice } from "../../lib/selectors";
import type { WishlistDeal } from "../../types/domain";

interface WishlistDealsViewProps {
  deals: WishlistDeal[];
  isRefreshing: boolean;
  onRefresh: () => void;
}

export function WishlistDealsView({ deals, isRefreshing, onRefresh }: WishlistDealsViewProps) {
  const sortedDeals = sortDealsByBestPrice(deals);
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Wishlist Deals</h1>
          <p>US/USD, authorized stores only, sorted low to high.</p>
        </div>
        <button aria-busy={isRefreshing} className="primary-button" disabled={isRefreshing} onClick={onRefresh} type="button">
          {isRefreshing ? "Refreshing..." : "Refresh prices"}
        </button>
      </header>
      <DataTable
        rows={sortedDeals}
        rowKey={(deal) => deal.appId}
        columns={[
          { key: "game", header: "Game", render: (deal) => <strong>{deal.title}</strong> },
          { key: "steam", header: "Steam", render: (deal) => formatMoney(deal.steamPrice) },
          { key: "best", header: "Best elsewhere", render: (deal) => `${formatMoney(deal.bestPrice)} ${deal.bestStore ?? ""}` },
          { key: "discount", header: "Discount", render: (deal) => formatPercent(deal.discountPercent) },
          { key: "history", header: "History", render: (deal) => (deal.isNewHistoricalLow ? "New low" : "Tracked") },
          { key: "alert", header: "Alert", render: (deal) => deal.alertState },
        ]}
      />
    </div>
  );
}
