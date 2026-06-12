import { renderHook, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { useDashboard } from "./useDashboard";

vi.mock("./api", () => ({
  loadDashboard: vi.fn().mockResolvedValue({ wishlistDeals: [], libraryGames: [], syncRuns: [] }),
  refreshNow: vi.fn().mockResolvedValue({ wishlistDeals: [], libraryGames: [], syncRuns: [] }),
}));

describe("useDashboard", () => {
  it("loads dashboard data on mount", async () => {
    const { result } = renderHook(() => useDashboard());
    await waitFor(() => expect(result.current.status).toBe("ready"));
    expect(result.current.dashboard?.wishlistDeals).toEqual([]);
  });
});
