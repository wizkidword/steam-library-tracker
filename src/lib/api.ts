import { invoke } from "@tauri-apps/api/core";
import type { LibraryGame, SyncRun, WishlistDeal } from "../types/domain";

export interface DashboardPayload {
  wishlistDeals: WishlistDeal[];
  libraryGames: LibraryGame[];
  syncRuns: SyncRun[];
}

export interface SetupStatus {
  steamId: string;
  defaultDiscountThreshold: number;
  hasSteamApiKey: boolean;
  hasItadApiKey: boolean;
}

export interface SaveSetupInput {
  steamId: string;
  steamApiKey: string;
  itadApiKey: string;
  defaultDiscountThreshold: number;
}

export function loadDashboard(): Promise<DashboardPayload> {
  return invoke<DashboardPayload>("load_dashboard");
}

export function refreshNow(): Promise<DashboardPayload> {
  return invoke<DashboardPayload>("refresh_now");
}

export function searchSteamDeals(query: string): Promise<WishlistDeal[]> {
  return invoke<WishlistDeal[]>("search_steam_deals", { query });
}

export function loadSetupStatus(): Promise<SetupStatus> {
  return invoke<SetupStatus>("load_setup_status");
}

export function saveSetup(input: SaveSetupInput): Promise<void> {
  return invoke<void>("save_setup", { ...input });
}

export function sendTestNotification(): Promise<void> {
  return invoke<void>("send_test_notification");
}
