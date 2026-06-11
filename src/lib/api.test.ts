import { beforeEach, describe, expect, it, vi } from "vitest";
import { loadDashboard } from "./api";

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
