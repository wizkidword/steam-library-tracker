import type { LibraryGame, WishlistDeal } from "../types/domain";

export function sortDealsByBestPrice(deals: WishlistDeal[]): WishlistDeal[] {
  return [...deals].sort((left, right) => priceOrInfinity(left) - priceOrInfinity(right));
}

export function getUnplayedGames(games: LibraryGame[]): LibraryGame[] {
  return games.filter((game) => game.playtimeForeverMinutes === 0);
}

export function getLibrarySummary(games: LibraryGame[]) {
  const unplayedGames = getUnplayedGames(games).length;
  return {
    totalGames: games.length,
    unplayedGames,
    playedGames: games.length - unplayedGames,
  };
}

function priceOrInfinity(deal: WishlistDeal): number {
  return deal.bestPrice?.amountCents ?? deal.steamPrice?.amountCents ?? Number.POSITIVE_INFINITY;
}
