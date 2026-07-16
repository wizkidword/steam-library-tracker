import { beforeEach, describe, expect, it, vi } from "vitest";
import { loadDashboard, loadSetupStatus, refreshNow, saveSetup, searchSteamDeals, sendTestNotification } from "./api";

vi.mock("@tauri-apps/api/core", () => ({
  invoke: vi.fn(),
}));

describe("loadDashboard", () => {
  beforeEach(() => vi.resetModules());

  it("invokes the backend dashboard command", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockResolvedValue({ wishlistDeals: [], libraryGames: [], syncRuns: [] });

    await expect(loadDashboard()).resolves.toEqual({ wishlistDeals: [], libraryGames: [], syncRuns: [] });
    expect(invoke).toHaveBeenCalledWith("load_dashboard");
  });
});

describe("setup commands", () => {
  it("loads setup status", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockResolvedValue({
      steamId: "76561198000000000",
      defaultDiscountThreshold: 50,
      hasSteamApiKey: true,
      hasItadApiKey: true,
    });

    await expect(loadSetupStatus()).resolves.toEqual({
      steamId: "76561198000000000",
      defaultDiscountThreshold: 50,
      hasSteamApiKey: true,
      hasItadApiKey: true,
    });
    expect(invoke).toHaveBeenCalledWith("load_setup_status");
  });

  it("saves setup values through the backend", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockResolvedValue(undefined);
    const input = {
      steamId: "76561198000000000",
      steamApiKey: "steam-key",
      itadApiKey: "itad-key",
      defaultDiscountThreshold: 50,
    };

    await expect(saveSetup(input)).resolves.toBeUndefined();
    expect(invoke).toHaveBeenCalledWith("save_setup", input);
  });
});

describe("refreshNow", () => {
  it("invokes the backend refresh command", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockResolvedValue({ wishlistDeals: [], libraryGames: [], syncRuns: [] });

    await expect(refreshNow()).resolves.toEqual({ wishlistDeals: [], libraryGames: [], syncRuns: [] });
    expect(invoke).toHaveBeenCalledWith("refresh_now");
  });
});

describe("searchSteamDeals", () => {
  it("invokes the backend search command with the query", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockResolvedValue([]);

    await expect(searchSteamDeals("hades")).resolves.toEqual([]);
    expect(invoke).toHaveBeenCalledWith("search_steam_deals", { query: "hades" });
  });
});

describe("sendTestNotification", () => {
  it("invokes the backend test notification command", async () => {
    const { invoke } = await import("@tauri-apps/api/core");
    vi.mocked(invoke).mockResolvedValue(undefined);

    await expect(sendTestNotification()).resolves.toBeUndefined();
    expect(invoke).toHaveBeenCalledWith("send_test_notification");
  });
});
