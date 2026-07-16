import { render, screen, within } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { refreshNow, searchSteamDeals } from "./lib/api";
import App from "./App";

vi.mock("./lib/api", () => {
  const dashboard = {
    wishlistDeals: [
      {
        appId: 111111,
        title: "Example Strategy Game",
        capsuleUrl: "https://cdn.example.test/strategy.jpg",
        steamPrice: { amountCents: 1499, currency: "USD" },
        bestPrice: { amountCents: 999, currency: "USD" },
        bestStore: "Fanatical",
        bestStoreUrl: "https://example.com/deal/strategy",
        priceOptions: [
          {
            store: "Steam",
            price: { amountCents: 1499, currency: "USD" },
            url: "https://store.steampowered.com/app/111111/",
            discountPercent: 50,
            isSteam: true,
          },
          {
            store: "Fanatical",
            price: { amountCents: 999, currency: "USD" },
            url: "https://example.com/deal/strategy",
            discountPercent: 75,
            isSteam: false,
          },
        ],
        discountPercent: 75,
        historicalLow: { amountCents: 899, currency: "USD" },
        isNewHistoricalLow: false,
        targetPrice: { amountCents: 1000, currency: "USD" },
        alertState: "matched",
        lastRefreshedIso: "2026-06-11T20:21:00.000Z",
      },
      {
        appId: 222222,
        title: "Example RPG",
        capsuleUrl: "https://cdn.example.test/rpg.jpg",
        steamPrice: { amountCents: 2999, currency: "USD" },
        bestPrice: { amountCents: 2999, currency: "USD" },
        bestStore: "Steam",
        bestStoreUrl: "https://store.steampowered.com/app/222222",
        priceOptions: [
          {
            store: "Steam",
            price: { amountCents: 2999, currency: "USD" },
            url: "https://store.steampowered.com/app/222222/",
            discountPercent: 40,
            isSteam: true,
          },
        ],
        discountPercent: 40,
        historicalLow: { amountCents: 2999, currency: "USD" },
        isNewHistoricalLow: true,
        targetPrice: null,
        alertState: "watching",
        lastRefreshedIso: "2026-06-11T20:21:00.000Z",
      },
    ],
    libraryGames: [
      {
        appId: 111111,
        title: "Example Strategy Game",
        capsuleUrl: "https://cdn.example.test/strategy.jpg",
        playtimeForeverMinutes: 0,
        achievementUnlocked: 0,
        achievementTotal: 80,
        lastSyncedIso: "2026-06-11T20:21:00.000Z",
      },
      {
        appId: 333333,
        title: "Example Builder",
        playtimeForeverMinutes: 1320,
        achievementUnlocked: 12,
        achievementTotal: 48,
        lastSyncedIso: "2026-06-11T20:21:00.000Z",
      },
    ],
    syncRuns: [
      {
        id: 1,
        startedAtIso: "2026-06-11T20:21:00.000Z",
        finishedAtIso: "2026-06-11T20:21:18.000Z",
        status: "success",
        message: "Seed refresh complete",
      },
    ],
  };

  return {
    loadDashboard: vi.fn().mockResolvedValue(dashboard),
    refreshNow: vi.fn().mockResolvedValue(dashboard),
    loadSetupStatus: vi.fn().mockResolvedValue({
      steamId: "",
      defaultDiscountThreshold: 50,
      hasSteamApiKey: false,
      hasItadApiKey: false,
    }),
    saveSetup: vi.fn().mockResolvedValue(undefined),
    searchSteamDeals: vi.fn().mockResolvedValue([
      {
        appId: 1145360,
        title: "Hades",
        capsuleUrl: "https://cdn.example.test/hades.jpg",
        steamPrice: { amountCents: 999, currency: "USD" },
        bestPrice: { amountCents: 799, currency: "USD" },
        bestStore: "Fanatical",
        bestStoreUrl: "https://example.com/deal/hades",
        priceOptions: [
          {
            store: "Steam",
            price: { amountCents: 999, currency: "USD" },
            url: "https://store.steampowered.com/app/1145360/",
            discountPercent: 60,
            isSteam: true,
          },
          {
            store: "Fanatical",
            price: { amountCents: 799, currency: "USD" },
            url: "https://example.com/deal/hades",
            discountPercent: 68,
            isSteam: false,
          },
        ],
        discountPercent: 68,
        historicalLow: { amountCents: 499, currency: "USD" },
        isNewHistoricalLow: false,
        targetPrice: null,
        alertState: "none",
        lastRefreshedIso: "2026-06-19T23:21:00.000Z",
      },
    ]),
    sendTestNotification: vi.fn().mockResolvedValue(undefined),
  };
});

describe("App", () => {
  it("opens on Wishlist Deals", async () => {
    render(<App />);
    expect(screen.getByRole("button", { name: "Wishlist Deals" })).toHaveAttribute("aria-current", "page");
    expect(screen.getByRole("heading", { name: "Wishlist Deals" })).toBeInTheDocument();
    expect(await screen.findByText("Example Strategy Game")).toBeInTheDocument();
  });

  it("shows wishlist games as selectable cover cards", async () => {
    render(<App />);

    expect(await screen.findByRole("button", { name: "List view" })).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByRole("img", { name: "Example Strategy Game cover" })).toHaveAttribute("src", "https://cdn.example.test/strategy.jpg");

    await userEvent.click(screen.getByRole("button", { name: "Example Strategy Game" }));

    expect(screen.getByRole("heading", { name: "Steam page preview" })).toBeInTheDocument();
    expect(screen.getByRole("link", { name: "Open Steam page" })).toHaveAttribute(
      "href",
      "https://store.steampowered.com/app/111111/"
    );
  });

  it("shows current store prices with Steam first and opens store deals through app code", async () => {
    const openSpy = vi.spyOn(window, "open").mockImplementation(() => null);
    render(<App />);

    await userEvent.click(await screen.findByRole("button", { name: "Example Strategy Game" }));

    const currentPrices = screen.getByRole("region", { name: "Current prices" });
    expect(within(currentPrices).getByText("Steam")).toBeInTheDocument();
    expect(within(currentPrices).getByText("Fanatical")).toBeInTheDocument();

    await userEvent.click(screen.getByRole("link", { name: "Open Fanatical deal" }));

    expect(openSpy).toHaveBeenCalledWith("https://example.com/deal/strategy", "_blank", "noopener,noreferrer");
    openSpy.mockRestore();
  });

  it("searches Steam games outside the wishlist and shows current prices", async () => {
    render(<App />);

    await userEvent.click(screen.getByRole("button", { name: "Game Search" }));
    await userEvent.type(screen.getByLabelText("Steam game search"), "hades");
    await userEvent.click(screen.getByRole("button", { name: "Search" }));

    expect(searchSteamDeals).toHaveBeenCalledWith("hades");
    expect(await screen.findByText("Hades")).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "Hades" }));

    const currentPrices = screen.getByRole("region", { name: "Current prices" });
    expect(within(currentPrices).getByText("Steam")).toBeInTheDocument();
    expect(within(currentPrices).getByText("Fanatical")).toBeInTheDocument();
    expect(within(currentPrices).getByText("$7.99")).toBeInTheDocument();
  });

  it("keeps selected game details docked while browsing long lists", async () => {
    render(<App />);

    await userEvent.click(await screen.findByRole("button", { name: "Example Strategy Game" }));

    expect(screen.getByLabelText("Example Strategy Game details")).toHaveAttribute("data-layout", "docked");
  });

  it("switches the library between card list and card grid views", async () => {
    render(<App />);

    await userEvent.click(screen.getByRole("button", { name: "Library" }));
    expect(await screen.findByRole("button", { name: "List view" })).toHaveAttribute("aria-pressed", "true");

    await userEvent.click(screen.getByRole("button", { name: "Grid view" }));

    expect(screen.getByRole("button", { name: "Grid view" })).toHaveAttribute("aria-pressed", "true");
    expect(screen.getByTestId("library-card-collection")).toHaveClass("game-card-grid");
    expect(screen.getByRole("img", { name: "Example Builder cover" })).toHaveAttribute(
      "src",
      "https://cdn.cloudflare.steamstatic.com/steam/apps/333333/header.jpg"
    );
  });

  it("shows strict unplayed games", async () => {
    render(<App />);
    await userEvent.click(screen.getByRole("button", { name: "Unplayed" }));
    expect(screen.getByRole("button", { name: "Unplayed" })).toHaveAttribute("aria-current", "page");
    expect(screen.getByRole("heading", { name: "Unplayed" })).toBeInTheDocument();
    expect(await screen.findByText("Example Strategy Game")).toBeInTheDocument();
    expect(screen.queryByText("Example Builder")).not.toBeInTheDocument();
  });

  it("shows seeded stats summary", async () => {
    render(<App />);
    await userEvent.click(screen.getByRole("button", { name: "Stats" }));
    expect(screen.getByRole("heading", { name: "Stats" })).toBeInTheDocument();
    expect(screen.getByText("Total games")).toBeInTheDocument();
    expect(screen.getByText("Played games")).toBeInTheDocument();
    expect(screen.getByText("Unplayed games")).toBeInTheDocument();
    expect(await screen.findByRole("cell", { name: "2" })).toBeInTheDocument();
    expect(screen.getAllByRole("cell", { name: "1" })).toHaveLength(2);
  });

  it("marks table headers as column scopes", async () => {
    render(<App />);
    await userEvent.click(screen.getByRole("button", { name: "Stats" }));
    expect(screen.getAllByRole("columnheader")[0]).toHaveAttribute("scope", "col");
  });

  it("shows setup controls and enables refresh", async () => {
    render(<App />);
    expect(await screen.findByRole("button", { name: "Refresh prices" })).toBeEnabled();
    await userEvent.click(screen.getByRole("button", { name: "Settings" }));
    expect(screen.getByLabelText("SteamID64 or profile URL")).toBeInTheDocument();
    expect(screen.getByLabelText("Steam Web API key")).toBeInTheDocument();
    expect(screen.getByLabelText("IsThereAnyDeal API key")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Save setup" })).toBeEnabled();
  });

  it("shows the latest sync message in the status banner", async () => {
    render(<App />);

    expect(await screen.findByText(/Seed refresh complete/i)).toBeInTheDocument();
  });

  it("shows cached-data error guidance when refresh fails", async () => {
    vi.mocked(refreshNow).mockRejectedValueOnce(new Error("Steam library: unavailable"));
    render(<App />);
    expect(await screen.findByText("Example Strategy Game")).toBeInTheDocument();

    await userEvent.click(screen.getByRole("button", { name: "Refresh prices" }));

    expect(await screen.findByText(/Steam library: unavailable/i)).toBeInTheDocument();
    expect(screen.getByText("Example Strategy Game")).toBeInTheDocument();
  });
});
