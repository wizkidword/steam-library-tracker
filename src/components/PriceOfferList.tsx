import { ExternalLink } from "lucide-react";
import { formatMoney, formatPercent } from "../lib/format";
import { getSteamStoreUrl, openWebPage } from "../lib/steam";
import type { PriceOption, WishlistDeal } from "../types/domain";

export function PriceOfferList({ deal }: { deal: WishlistDeal }) {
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
