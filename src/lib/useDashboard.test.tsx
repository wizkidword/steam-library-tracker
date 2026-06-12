import { act, renderHook, waitFor } from "@testing-library/react";
import { describe, expect, it, vi } from "vitest";
import { refreshNow } from "./api";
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

  it("keeps cached data and reports an error when refresh fails", async () => {
    vi.mocked(refreshNow).mockRejectedValueOnce(new Error("Steam library: unavailable"));
    const { result } = renderHook(() => useDashboard());
    await waitFor(() => expect(result.current.status).toBe("ready"));

    await act(async () => {
      await result.current.refresh();
    });

    await waitFor(() => expect(result.current.status).toBe("error"));
    expect(result.current.error).toBe("Steam library: unavailable");
    expect(result.current.dashboard?.wishlistDeals).toEqual([]);
  });
});
