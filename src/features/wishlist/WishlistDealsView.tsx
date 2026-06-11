import { DataTable } from "../../components/DataTable";
import { seedWishlistDeals } from "../../data/seed";
import { formatMoney, formatPercent } from "../../lib/format";
import { sortDealsByBestPrice } from "../../lib/selectors";

export function WishlistDealsView() {
  const deals = sortDealsByBestPrice(seedWishlistDeals);
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Wishlist Deals</h1>
          <p>US/USD, authorized stores only, sorted low to high.</p>
        </div>
        <button className="primary-button" disabled type="button">
          Refresh prices
        </button>
      </header>
      <DataTable
        rows={deals}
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
