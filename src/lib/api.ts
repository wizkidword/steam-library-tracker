import { invoke } from "@tauri-apps/api/core";
import type { LibraryGame, SyncRun, WishlistDeal } from "../types/domain";

export interface DashboardPayload {
  wishlistDeals: WishlistDeal[];
  libraryGames: LibraryGame[];
  syncRuns: SyncRun[];
}

export function loadDashboard(): Promise<DashboardPayload> {
  return invoke<DashboardPayload>("load_dashboard");
}
