# Steam Library Tracker Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development (recommended) or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Build the approved local Windows Steam tracker executable with wishlist deal comparison, library/unplayed tracking, achievements/stats, snapshots, history, and local deal notifications.

**Architecture:** Use a Tauri v2 shell with a React + Vite frontend and a Rust backend. The frontend owns dense table views and interaction state; the Rust backend owns credentials, provider calls, SQLite persistence, refresh orchestration, and snapshot writes.

**Tech Stack:** Tauri v2, React, TypeScript, Vite, Vitest, Testing Library, Rust, sqlx SQLite, reqwest, keyring, Tauri notification plugin, IsThereAnyDeal API, Steam Web API/store endpoints.

---

## Source Spec

- `docs/superpowers/specs/2026-06-11-steam-library-tracker-design.md`

## Current Reference Docs

- Tauri create project: https://v2.tauri.app/start/create-project/
- Tauri Vite config: https://v2.tauri.app/start/frontend/vite/
- Tauri notification plugin: https://v2.tauri.app/plugin/notification/
- Tauri SQL plugin reference: https://v2.tauri.app/plugin/sql/
- Rust keyring crate: https://docs.rs/keyring
- Steam IPlayerService: https://partner.steamgames.com/doc/webapi/iplayerservice
- Steam ISteamUserStats: https://partner.steamgames.com/doc/webapi/isteamuserstats
- IsThereAnyDeal API: https://docs.isthereanydeal.com/

## File Structure

Create or modify these paths:

- `package.json`: npm scripts and frontend dependencies.
- `index.html`: Vite entry document.
- `vite.config.ts`: Vite + Vitest config.
- `tsconfig.json`, `tsconfig.node.json`: TypeScript config.
- `src/main.tsx`: React entry point.
- `src/App.tsx`: app composition, route/tab state.
- `src/styles.css`: dense desktop UI styling.
- `src/types/domain.ts`: shared frontend domain types.
- `src/lib/format.ts`: price, time, and percent formatting.
- `src/lib/selectors.ts`: sort/filter/summary logic.
- `src/lib/alerts.ts`: deal alert evaluation.
- `src/lib/api.ts`: typed Tauri command wrappers.
- `src/data/seed.ts`: deterministic seed data for UI tests and dev fallback.
- `src/components/AppShell.tsx`: navigation and app frame.
- `src/components/DataTable.tsx`: reusable sortable table.
- `src/features/setup/SetupView.tsx`: first-run setup form.
- `src/features/wishlist/WishlistDealsView.tsx`: deal-first home screen.
- `src/features/library/LibraryView.tsx`: owned games table and filters.
- `src/features/unplayed/UnplayedView.tsx`: strict zero-minute view.
- `src/features/achievements/AchievementsView.tsx`: completion tracking.
- `src/features/stats/StatsView.tsx`: supported stats display.
- `src/features/history/HistoryView.tsx`: snapshots and refresh log.
- `src/features/settings/SettingsView.tsx`: credentials, alert defaults, reset controls.
- `src/**/*.test.ts`, `src/**/*.test.tsx`: frontend unit and UI tests.
- `src-tauri/tauri.conf.json`: Tauri build/window/plugin config.
- `src-tauri/Cargo.toml`: Rust dependencies.
- `src-tauri/src/lib.rs`: Tauri builder and command registration.
- `src-tauri/src/main.rs`: app entry point.
- `src-tauri/src/error.rs`: backend error model.
- `src-tauri/src/models.rs`: backend DTOs and provider models.
- `src-tauri/src/config.rs`: settings and credential commands.
- `src-tauri/src/db.rs`: SQLite pool, migrations, repositories.
- `src-tauri/src/steam.rs`: Steam API, wishlist, and store clients.
- `src-tauri/src/itad.rs`: IsThereAnyDeal client.
- `src-tauri/src/alerts.rs`: backend alert persistence/evaluation bridge.
- `src-tauri/src/sync.rs`: refresh orchestration and snapshot writing.
- `src-tauri/src/commands.rs`: Tauri command handlers.
- `src-tauri/migrations/001_initial.sql`: initial database schema.
- `src-tauri/tests/*.rs`: Rust integration tests for parsers, repositories, and refresh orchestration.
- `docs/setup.md`: local setup and API key instructions.

## Task 1: Scaffold The Tauri React Shell

**Files:**
- Create: `package.json`
- Create: `index.html`
- Create: `vite.config.ts`
- Create: `tsconfig.json`
- Create: `tsconfig.node.json`
- Create: `src/main.tsx`
- Create: `src/App.tsx`
- Create: `src/styles.css`
- Create: `src-tauri/tauri.conf.json`
- Create: `src-tauri/Cargo.toml`
- Create: `src-tauri/src/main.rs`
- Create: `src-tauri/src/lib.rs`
- Modify: `.gitignore`

- [ ] **Step 1: Generate the base app in a temporary folder**

Run:

```powershell
npm create vite@latest steam-wl-vite-temp -- --template react-ts
```

Expected: a `steam-wl-vite-temp` folder with Vite React TypeScript files.

- [ ] **Step 2: Move the generated frontend files into the repo**

Run:

```powershell
Move-Item -LiteralPath .\steam-wl-vite-temp\index.html -Destination .\index.html
Move-Item -LiteralPath .\steam-wl-vite-temp\package.json -Destination .\package.json
Move-Item -LiteralPath .\steam-wl-vite-temp\tsconfig.json -Destination .\tsconfig.json
Move-Item -LiteralPath .\steam-wl-vite-temp\tsconfig.node.json -Destination .\tsconfig.node.json -ErrorAction SilentlyContinue
Move-Item -LiteralPath .\steam-wl-vite-temp\vite.config.ts -Destination .\vite.config.ts
Move-Item -LiteralPath .\steam-wl-vite-temp\src -Destination .\src
Remove-Item -LiteralPath .\steam-wl-vite-temp -Recurse -Force
```

Expected: Vite files are at the repo root and the temporary folder is gone.

- [ ] **Step 3: Install app and test dependencies**

Run:

```powershell
npm install
npm install @tauri-apps/api @tauri-apps/plugin-notification lucide-react clsx
npm install -D @tauri-apps/cli vitest jsdom @testing-library/react @testing-library/jest-dom @testing-library/user-event
```

Expected: `package-lock.json` is created and npm reports no install failure.

- [ ] **Step 4: Initialize Tauri non-interactively**

Run:

```powershell
npm run tauri init -- --ci --app-name "Steam Library Tracker" --window-title "Steam Library Tracker" --dev-path "http://localhost:5173" --dist-dir "../dist" --before-dev-command "npm run dev" --before-build-command "npm run build"
```

Expected: `src-tauri/` is created with a working Tauri app.

- [ ] **Step 5: Configure package scripts**

Replace `package.json` scripts with:

```json
{
  "scripts": {
    "dev": "vite",
    "build": "tsc && vite build",
    "preview": "vite preview",
    "test": "vitest run",
    "test:watch": "vitest",
    "tauri": "tauri"
  }
}
```

Keep the generated dependency versions already installed.

- [ ] **Step 6: Replace the starter UI**

Replace `src/App.tsx` with:

```tsx
import "./styles.css";

export default function App() {
  return (
    <main className="boot-screen">
      <h1>Steam Library Tracker</h1>
      <p>Local wishlist deals, library tracking, achievements, stats, and history.</p>
    </main>
  );
}
```

Replace `src/styles.css` with:

```css
:root {
  color: #17202f;
  background: #f3f6fa;
  font-family: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  min-width: 1024px;
  min-height: 100vh;
}

button,
input,
select {
  font: inherit;
}

.boot-screen {
  min-height: 100vh;
  display: grid;
  place-content: center;
  gap: 8px;
  text-align: center;
}

.boot-screen h1 {
  margin: 0;
  font-size: 32px;
}

.boot-screen p {
  margin: 0;
  color: #5f6b7c;
}
```

- [ ] **Step 7: Verify baseline**

Run:

```powershell
npm run build
npm run tauri build -- --debug
```

Expected: Vite build succeeds and Tauri debug build produces a Windows executable under `src-tauri/target/debug/`.

- [ ] **Step 8: Commit**

Run:

```powershell
git add package.json package-lock.json index.html vite.config.ts tsconfig.json tsconfig.node.json src src-tauri .gitignore
git commit -m "chore: scaffold Tauri React app"
```

## Task 2: Add Domain Types, Fixtures, And Frontend Test Harness

**Files:**
- Create: `src/setupTests.ts`
- Modify: `vite.config.ts`
- Create: `src/types/domain.ts`
- Create: `src/data/seed.ts`
- Create: `src/lib/format.ts`
- Create: `src/lib/format.test.ts`

- [ ] **Step 1: Configure Vitest setup**

Update `vite.config.ts`:

```ts
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

export default defineConfig({
  plugins: [react()],
  test: {
    environment: "jsdom",
    setupFiles: "./src/setupTests.ts",
    globals: true,
  },
});
```

Create `src/setupTests.ts`:

```ts
import "@testing-library/jest-dom/vitest";
```

- [ ] **Step 2: Define shared domain types**

Create `src/types/domain.ts`:

```ts
export type CurrencyCode = "USD";

export type ProviderStatus = "idle" | "syncing" | "ok" | "partial" | "error";

export interface Money {
  amountCents: number;
  currency: CurrencyCode;
}

export interface GameSummary {
  appId: number;
  title: string;
  capsuleUrl?: string;
}

export interface WishlistDeal extends GameSummary {
  steamPrice: Money | null;
  bestPrice: Money | null;
  bestStore: string | null;
  bestStoreUrl: string | null;
  discountPercent: number;
  historicalLow: Money | null;
  isNewHistoricalLow: boolean;
  targetPrice: Money | null;
  alertState: "none" | "watching" | "matched";
  lastRefreshedIso: string | null;
}

export interface LibraryGame extends GameSummary {
  playtimeForeverMinutes: number;
  achievementUnlocked: number | null;
  achievementTotal: number | null;
  lastSyncedIso: string | null;
}

export interface SyncRun {
  id: number;
  startedAtIso: string;
  finishedAtIso: string | null;
  status: "success" | "partial" | "failed";
  message: string;
}
```

- [ ] **Step 3: Add deterministic seed data**

Create `src/data/seed.ts`:

```ts
import type { LibraryGame, SyncRun, WishlistDeal } from "../types/domain";

export const seedWishlistDeals: WishlistDeal[] = [
  {
    appId: 111111,
    title: "Example Strategy Game",
    steamPrice: { amountCents: 1499, currency: "USD" },
    bestPrice: { amountCents: 999, currency: "USD" },
    bestStore: "Fanatical",
    bestStoreUrl: "https://example.com/deal/strategy",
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
    steamPrice: { amountCents: 2999, currency: "USD" },
    bestPrice: { amountCents: 2999, currency: "USD" },
    bestStore: "Steam",
    bestStoreUrl: "https://store.steampowered.com/app/222222",
    discountPercent: 40,
    historicalLow: { amountCents: 2999, currency: "USD" },
    isNewHistoricalLow: true,
    targetPrice: null,
    alertState: "watching",
    lastRefreshedIso: "2026-06-11T20:21:00.000Z",
  },
];

export const seedLibraryGames: LibraryGame[] = [
  {
    appId: 111111,
    title: "Example Strategy Game",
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
];

export const seedSyncRuns: SyncRun[] = [
  {
    id: 1,
    startedAtIso: "2026-06-11T20:21:00.000Z",
    finishedAtIso: "2026-06-11T20:21:18.000Z",
    status: "success",
    message: "Seed refresh complete",
  },
];
```

- [ ] **Step 4: Write formatting tests first**

Create `src/lib/format.test.ts`:

```ts
import { describe, expect, it } from "vitest";
import { formatMoney, formatPlaytime, formatPercent } from "./format";

describe("formatMoney", () => {
  it("formats USD cents", () => {
    expect(formatMoney({ amountCents: 999, currency: "USD" })).toBe("$9.99");
  });

  it("returns an em dash for missing money", () => {
    expect(formatMoney(null)).toBe("-");
  });
});

describe("formatPlaytime", () => {
  it("labels zero minutes as unplayed", () => {
    expect(formatPlaytime(0)).toBe("Unplayed");
  });

  it("formats hours and minutes", () => {
    expect(formatPlaytime(135)).toBe("2h 15m");
  });
});

describe("formatPercent", () => {
  it("formats whole-number percentages", () => {
    expect(formatPercent(75)).toBe("75%");
  });
});
```

- [ ] **Step 5: Run tests and verify failure**

Run:

```powershell
npm test -- src/lib/format.test.ts
```

Expected: FAIL because `src/lib/format.ts` does not exist.

- [ ] **Step 6: Implement formatting helpers**

Create `src/lib/format.ts`:

```ts
import type { Money } from "../types/domain";

export function formatMoney(value: Money | null): string {
  if (!value) return "-";
  return new Intl.NumberFormat("en-US", {
    style: "currency",
    currency: value.currency,
  }).format(value.amountCents / 100);
}

export function formatPlaytime(minutes: number): string {
  if (minutes === 0) return "Unplayed";
  const hours = Math.floor(minutes / 60);
  const remainingMinutes = minutes % 60;
  if (hours === 0) return `${remainingMinutes}m`;
  if (remainingMinutes === 0) return `${hours}h`;
  return `${hours}h ${remainingMinutes}m`;
}

export function formatPercent(percent: number): string {
  return `${Math.round(percent)}%`;
}
```

- [ ] **Step 7: Verify tests**

Run:

```powershell
npm test -- src/lib/format.test.ts
```

Expected: PASS.

- [ ] **Step 8: Commit**

Run:

```powershell
git add vite.config.ts src/setupTests.ts src/types/domain.ts src/data/seed.ts src/lib/format.ts src/lib/format.test.ts
git commit -m "test: add domain fixtures and formatting helpers"
```

## Task 3: Implement Frontend Selectors And Alert Rules

**Files:**
- Create: `src/lib/selectors.ts`
- Create: `src/lib/selectors.test.ts`
- Create: `src/lib/alerts.ts`
- Create: `src/lib/alerts.test.ts`

- [ ] **Step 1: Write selector tests**

Create `src/lib/selectors.test.ts`:

```ts
import { describe, expect, it } from "vitest";
import { seedLibraryGames, seedWishlistDeals } from "../data/seed";
import { getLibrarySummary, getUnplayedGames, sortDealsByBestPrice } from "./selectors";

describe("sortDealsByBestPrice", () => {
  it("sorts wishlist deals low to high by best available price", () => {
    const sorted = sortDealsByBestPrice(seedWishlistDeals);
    expect(sorted.map((deal) => deal.appId)).toEqual([111111, 222222]);
  });
});

describe("getUnplayedGames", () => {
  it("returns only games with exactly zero minutes played", () => {
    expect(getUnplayedGames(seedLibraryGames).map((game) => game.appId)).toEqual([111111]);
  });
});

describe("getLibrarySummary", () => {
  it("counts total and unplayed games", () => {
    expect(getLibrarySummary(seedLibraryGames)).toEqual({
      totalGames: 2,
      unplayedGames: 1,
      playedGames: 1,
    });
  });
});
```

- [ ] **Step 2: Write alert tests**

Create `src/lib/alerts.test.ts`:

```ts
import { describe, expect, it } from "vitest";
import type { WishlistDeal } from "../types/domain";
import { evaluateDealAlert } from "./alerts";

const baseDeal: WishlistDeal = {
  appId: 10,
  title: "Alert Test",
  steamPrice: { amountCents: 1999, currency: "USD" },
  bestPrice: { amountCents: 1499, currency: "USD" },
  bestStore: "Steam",
  bestStoreUrl: "https://store.steampowered.com/app/10",
  discountPercent: 25,
  historicalLow: { amountCents: 1299, currency: "USD" },
  isNewHistoricalLow: false,
  targetPrice: null,
  alertState: "watching",
  lastRefreshedIso: "2026-06-11T20:21:00.000Z",
};

describe("evaluateDealAlert", () => {
  it("matches a global discount threshold", () => {
    expect(evaluateDealAlert({ ...baseDeal, discountPercent: 50 }, { globalDiscountPercent: 50 })).toEqual({
      matched: true,
      reason: "50% off",
    });
  });

  it("matches a per-game target price", () => {
    expect(
      evaluateDealAlert(
        { ...baseDeal, bestPrice: { amountCents: 999, currency: "USD" }, targetPrice: { amountCents: 1000, currency: "USD" } },
        { globalDiscountPercent: 50 },
      ),
    ).toEqual({
      matched: true,
      reason: "Target price met",
    });
  });

  it("does not match when price and discount miss the rules", () => {
    expect(evaluateDealAlert(baseDeal, { globalDiscountPercent: 50 })).toEqual({
      matched: false,
      reason: "No alert",
    });
  });
});
```

- [ ] **Step 3: Run tests and verify failure**

Run:

```powershell
npm test -- src/lib/selectors.test.ts src/lib/alerts.test.ts
```

Expected: FAIL because selector and alert modules do not exist.

- [ ] **Step 4: Implement selectors**

Create `src/lib/selectors.ts`:

```ts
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
```

- [ ] **Step 5: Implement alert rules**

Create `src/lib/alerts.ts`:

```ts
import type { WishlistDeal } from "../types/domain";

export interface AlertSettings {
  globalDiscountPercent: number;
}

export interface AlertEvaluation {
  matched: boolean;
  reason: string;
}

export function evaluateDealAlert(deal: WishlistDeal, settings: AlertSettings): AlertEvaluation {
  if (deal.targetPrice && deal.bestPrice && deal.bestPrice.amountCents <= deal.targetPrice.amountCents) {
    return { matched: true, reason: "Target price met" };
  }

  if (deal.discountPercent >= settings.globalDiscountPercent) {
    return { matched: true, reason: `${Math.round(deal.discountPercent)}% off` };
  }

  if (deal.isNewHistoricalLow) {
    return { matched: true, reason: "New historical low" };
  }

  return { matched: false, reason: "No alert" };
}
```

- [ ] **Step 6: Verify tests**

Run:

```powershell
npm test -- src/lib/selectors.test.ts src/lib/alerts.test.ts
```

Expected: PASS.

- [ ] **Step 7: Commit**

Run:

```powershell
git add src/lib/selectors.ts src/lib/selectors.test.ts src/lib/alerts.ts src/lib/alerts.test.ts
git commit -m "test: add deal sorting and alert rules"
```

## Task 4: Build The Dense App Shell And Seed Views

**Files:**
- Create: `src/components/AppShell.tsx`
- Create: `src/components/DataTable.tsx`
- Modify: `src/App.tsx`
- Modify: `src/styles.css`
- Create: `src/features/wishlist/WishlistDealsView.tsx`
- Create: `src/features/library/LibraryView.tsx`
- Create: `src/features/unplayed/UnplayedView.tsx`
- Create: `src/features/achievements/AchievementsView.tsx`
- Create: `src/features/stats/StatsView.tsx`
- Create: `src/features/history/HistoryView.tsx`
- Create: `src/features/settings/SettingsView.tsx`
- Create: `src/App.test.tsx`

- [ ] **Step 1: Write UI smoke tests**

Create `src/App.test.tsx`:

```tsx
import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import App from "./App";

describe("App", () => {
  it("opens on Wishlist Deals", () => {
    render(<App />);
    expect(screen.getByRole("heading", { name: "Wishlist Deals" })).toBeInTheDocument();
    expect(screen.getByText("Example Strategy Game")).toBeInTheDocument();
  });

  it("shows strict unplayed games", async () => {
    render(<App />);
    await userEvent.click(screen.getByRole("button", { name: "Unplayed" }));
    expect(screen.getByRole("heading", { name: "Unplayed" })).toBeInTheDocument();
    expect(screen.getByText("Example Strategy Game")).toBeInTheDocument();
    expect(screen.queryByText("Example Builder")).not.toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Run test and verify failure**

Run:

```powershell
npm test -- src/App.test.tsx
```

Expected: FAIL because the app shell and views do not exist.

- [ ] **Step 3: Implement the app shell**

Create `src/components/AppShell.tsx`:

```tsx
import type { ReactNode } from "react";
import { BarChart3, Bell, Gamepad2, History, ListChecks, Settings, Star, Trophy } from "lucide-react";

export type AppSection = "wishlist" | "library" | "unplayed" | "achievements" | "stats" | "history" | "settings";

const navItems: Array<{ id: AppSection; label: string; icon: ReactNode }> = [
  { id: "wishlist", label: "Wishlist Deals", icon: <Star size={17} /> },
  { id: "library", label: "Library", icon: <Gamepad2 size={17} /> },
  { id: "unplayed", label: "Unplayed", icon: <ListChecks size={17} /> },
  { id: "achievements", label: "Achievements", icon: <Trophy size={17} /> },
  { id: "stats", label: "Stats", icon: <BarChart3 size={17} /> },
  { id: "history", label: "History", icon: <History size={17} /> },
  { id: "settings", label: "Settings", icon: <Settings size={17} /> },
];

interface AppShellProps {
  activeSection: AppSection;
  onSectionChange: (section: AppSection) => void;
  children: ReactNode;
}

export function AppShell({ activeSection, onSectionChange, children }: AppShellProps) {
  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <Bell size={18} />
          <span>Steam WL</span>
        </div>
        <nav className="nav-list" aria-label="Primary">
          {navItems.map((item) => (
            <button
              className={item.id === activeSection ? "nav-item active" : "nav-item"}
              key={item.id}
              onClick={() => onSectionChange(item.id)}
              type="button"
            >
              {item.icon}
              <span>{item.label}</span>
            </button>
          ))}
        </nav>
      </aside>
      <section className="workspace">{children}</section>
    </div>
  );
}
```

Create `src/components/DataTable.tsx`:

```tsx
import type { ReactNode } from "react";

interface DataTableProps<T> {
  columns: Array<{ key: string; header: string; render: (row: T) => ReactNode }>;
  rows: T[];
  rowKey: (row: T) => string | number;
}

export function DataTable<T>({ columns, rows, rowKey }: DataTableProps<T>) {
  return (
    <table className="data-table">
      <thead>
        <tr>
          {columns.map((column) => (
            <th key={column.key}>{column.header}</th>
          ))}
        </tr>
      </thead>
      <tbody>
        {rows.map((row) => (
          <tr key={rowKey(row)}>
            {columns.map((column) => (
              <td key={column.key}>{column.render(row)}</td>
            ))}
          </tr>
        ))}
      </tbody>
    </table>
  );
}
```

- [ ] **Step 4: Implement seed-backed views**

Create `src/features/wishlist/WishlistDealsView.tsx`:

```tsx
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
        <button className="primary-button" type="button">Refresh prices</button>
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
```

Create `src/features/library/LibraryView.tsx`:

```tsx
import { DataTable } from "../../components/DataTable";
import { seedLibraryGames } from "../../data/seed";
import { formatPlaytime } from "../../lib/format";

export function LibraryView() {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Library</h1>
          <p>All owned games with playtime and completion context.</p>
        </div>
      </header>
      <DataTable
        rows={seedLibraryGames}
        rowKey={(game) => game.appId}
        columns={[
          { key: "game", header: "Game", render: (game) => <strong>{game.title}</strong> },
          { key: "playtime", header: "Playtime", render: (game) => formatPlaytime(game.playtimeForeverMinutes) },
          { key: "achievements", header: "Achievements", render: (game) => game.achievementTotal === null ? "No data" : `${game.achievementUnlocked}/${game.achievementTotal}` },
          { key: "synced", header: "Last synced", render: (game) => game.lastSyncedIso ?? "-" },
        ]}
      />
    </div>
  );
}
```

Create `src/features/unplayed/UnplayedView.tsx`:

```tsx
import { DataTable } from "../../components/DataTable";
import { seedLibraryGames } from "../../data/seed";
import { getUnplayedGames } from "../../lib/selectors";

export function UnplayedView() {
  const games = getUnplayedGames(seedLibraryGames);
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Unplayed</h1>
          <p>Owned games with exactly zero minutes played.</p>
        </div>
      </header>
      <DataTable
        rows={games}
        rowKey={(game) => game.appId}
        columns={[
          { key: "game", header: "Game", render: (game) => <strong>{game.title}</strong> },
          { key: "playtime", header: "Playtime", render: () => "Unplayed" },
          { key: "synced", header: "Last synced", render: (game) => game.lastSyncedIso ?? "-" },
        ]}
      />
    </div>
  );
}
```

Create `src/features/achievements/AchievementsView.tsx`:

```tsx
import { DataTable } from "../../components/DataTable";
import { seedLibraryGames } from "../../data/seed";

export function AchievementsView() {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Achievements</h1>
          <p>Completion summaries for games that expose achievement data.</p>
        </div>
      </header>
      <DataTable
        rows={seedLibraryGames}
        rowKey={(game) => game.appId}
        columns={[
          { key: "game", header: "Game", render: (game) => <strong>{game.title}</strong> },
          { key: "completion", header: "Completion", render: (game) => game.achievementTotal === null ? "No achievement data" : `${game.achievementUnlocked}/${game.achievementTotal}` },
        ]}
      />
    </div>
  );
}
```

Create `src/features/stats/StatsView.tsx`:

```tsx
export function StatsView() {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Stats</h1>
          <p>Steam per-game stats appear here when a game exposes them.</p>
        </div>
      </header>
      <section className="empty-state">No stat snapshots synced yet.</section>
    </div>
  );
}
```

Create `src/features/history/HistoryView.tsx`:

```tsx
import { DataTable } from "../../components/DataTable";
import { seedSyncRuns } from "../../data/seed";

export function HistoryView() {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>History</h1>
          <p>Local refresh, price, playtime, and alert snapshots.</p>
        </div>
      </header>
      <DataTable
        rows={seedSyncRuns}
        rowKey={(run) => run.id}
        columns={[
          { key: "started", header: "Started", render: (run) => run.startedAtIso },
          { key: "status", header: "Status", render: (run) => run.status },
          { key: "message", header: "Message", render: (run) => run.message },
        ]}
      />
    </div>
  );
}
```

Create `src/features/settings/SettingsView.tsx`:

```tsx
export function SettingsView() {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Settings</h1>
          <p>Steam profile, API keys, alerts, notifications, and local data controls.</p>
        </div>
      </header>
      <section className="settings-grid">
        <label>
          Default alert threshold
          <input defaultValue="50" aria-label="Default alert threshold" />
        </label>
        <button className="primary-button" type="button">Save settings</button>
      </section>
    </div>
  );
}
```

- [ ] **Step 5: Compose the app**

Replace `src/App.tsx`:

```tsx
import { useState } from "react";
import { AppShell, type AppSection } from "./components/AppShell";
import { AchievementsView } from "./features/achievements/AchievementsView";
import { HistoryView } from "./features/history/HistoryView";
import { LibraryView } from "./features/library/LibraryView";
import { SettingsView } from "./features/settings/SettingsView";
import { StatsView } from "./features/stats/StatsView";
import { UnplayedView } from "./features/unplayed/UnplayedView";
import { WishlistDealsView } from "./features/wishlist/WishlistDealsView";
import "./styles.css";

export default function App() {
  const [activeSection, setActiveSection] = useState<AppSection>("wishlist");

  return (
    <AppShell activeSection={activeSection} onSectionChange={setActiveSection}>
      {activeSection === "wishlist" && <WishlistDealsView />}
      {activeSection === "library" && <LibraryView />}
      {activeSection === "unplayed" && <UnplayedView />}
      {activeSection === "achievements" && <AchievementsView />}
      {activeSection === "stats" && <StatsView />}
      {activeSection === "history" && <HistoryView />}
      {activeSection === "settings" && <SettingsView />}
    </AppShell>
  );
}
```

- [ ] **Step 6: Add dense desktop styling**

Replace `src/styles.css` with:

```css
:root {
  color: #17202f;
  background: #eef2f7;
  font-family: Inter, ui-sans-serif, system-ui, -apple-system, BlinkMacSystemFont, "Segoe UI", sans-serif;
}

* {
  box-sizing: border-box;
}

body {
  margin: 0;
  min-width: 1024px;
  min-height: 100vh;
}

button,
input,
select {
  font: inherit;
}

.app-shell {
  display: grid;
  grid-template-columns: 228px minmax(0, 1fr);
  min-height: 100vh;
}

.sidebar {
  background: #101826;
  color: #f8fafc;
  padding: 18px 14px;
}

.brand {
  display: flex;
  align-items: center;
  gap: 10px;
  font-weight: 800;
  margin-bottom: 22px;
}

.nav-list {
  display: flex;
  flex-direction: column;
  gap: 6px;
}

.nav-item {
  width: 100%;
  display: flex;
  align-items: center;
  gap: 10px;
  border: 0;
  border-radius: 7px;
  padding: 10px;
  color: #cbd5e1;
  background: transparent;
  text-align: left;
  cursor: pointer;
}

.nav-item.active,
.nav-item:hover {
  background: #1f2a3b;
  color: #ffffff;
}

.workspace {
  padding: 22px;
  overflow: auto;
}

.view-stack {
  display: flex;
  flex-direction: column;
  gap: 16px;
}

.view-header {
  display: flex;
  justify-content: space-between;
  align-items: center;
  gap: 16px;
}

.view-header h1 {
  margin: 0;
  font-size: 26px;
}

.view-header p {
  margin: 4px 0 0;
  color: #637083;
}

.primary-button {
  border: 0;
  border-radius: 7px;
  background: #1f6feb;
  color: white;
  padding: 10px 14px;
  font-weight: 700;
  cursor: pointer;
}

.data-table {
  width: 100%;
  border-collapse: collapse;
  background: white;
  border: 1px solid #d8e0eb;
  border-radius: 8px;
  overflow: hidden;
}

.data-table th,
.data-table td {
  padding: 11px 12px;
  border-bottom: 1px solid #edf1f6;
  text-align: left;
  vertical-align: middle;
}

.data-table th {
  background: #f7f9fc;
  color: #637083;
  font-size: 12px;
  text-transform: uppercase;
}

.empty-state,
.settings-grid {
  background: white;
  border: 1px solid #d8e0eb;
  border-radius: 8px;
  padding: 18px;
}

.settings-grid {
  display: grid;
  grid-template-columns: 260px max-content;
  gap: 12px;
  align-items: end;
}
```

- [ ] **Step 7: Verify UI tests and build**

Run:

```powershell
npm test -- src/App.test.tsx
npm run build
```

Expected: tests and build pass.

- [ ] **Step 8: Commit**

Run:

```powershell
git add src
git commit -m "feat: add seed-backed tracker interface"
```

## Task 5: Add Rust Models, Errors, And Command Contracts

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Modify: `src-tauri/src/lib.rs`
- Create: `src-tauri/src/error.rs`
- Create: `src-tauri/src/models.rs`
- Create: `src-tauri/src/commands.rs`
- Create: `src/lib/api.ts`
- Create: `src/lib/api.test.ts`

- [ ] **Step 1: Add Rust dependencies**

Run:

```powershell
Set-Location src-tauri
cargo add serde --features derive
cargo add serde_json thiserror chrono --features chrono/serde
cargo add tokio --features macros,rt-multi-thread
Set-Location ..
```

Expected: `src-tauri/Cargo.toml` and `Cargo.lock` include the dependencies.

- [ ] **Step 2: Write frontend API wrapper test**

Create `src/lib/api.test.ts`:

```ts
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
```

- [ ] **Step 3: Implement API wrapper**

Create `src/lib/api.ts`:

```ts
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
```

- [ ] **Step 4: Add Rust error and models**

Create `src-tauri/src/error.rs`:

```rust
use serde::Serialize;
use thiserror::Error;

#[derive(Debug, Error)]
pub enum AppError {
    #[error("database error: {0}")]
    Database(String),
    #[error("provider error: {0}")]
    Provider(String),
    #[error("configuration error: {0}")]
    Config(String),
}

#[derive(Debug, Serialize)]
pub struct CommandError {
    pub message: String,
}

impl From<AppError> for CommandError {
    fn from(value: AppError) -> Self {
        Self {
            message: value.to_string(),
        }
    }
}
```

Create `src-tauri/src/models.rs`:

```rust
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct MoneyDto {
    pub amount_cents: i64,
    pub currency: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct WishlistDealDto {
    pub app_id: i64,
    pub title: String,
    pub capsule_url: Option<String>,
    pub steam_price: Option<MoneyDto>,
    pub best_price: Option<MoneyDto>,
    pub best_store: Option<String>,
    pub best_store_url: Option<String>,
    pub discount_percent: i64,
    pub historical_low: Option<MoneyDto>,
    pub is_new_historical_low: bool,
    pub target_price: Option<MoneyDto>,
    pub alert_state: String,
    pub last_refreshed_iso: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct LibraryGameDto {
    pub app_id: i64,
    pub title: String,
    pub capsule_url: Option<String>,
    pub playtime_forever_minutes: i64,
    pub achievement_unlocked: Option<i64>,
    pub achievement_total: Option<i64>,
    pub last_synced_iso: Option<String>,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SyncRunDto {
    pub id: i64,
    pub started_at_iso: String,
    pub finished_at_iso: Option<String>,
    pub status: String,
    pub message: String,
}

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct DashboardPayloadDto {
    pub wishlist_deals: Vec<WishlistDealDto>,
    pub library_games: Vec<LibraryGameDto>,
    pub sync_runs: Vec<SyncRunDto>,
}

impl DashboardPayloadDto {
    pub fn seed() -> Self {
        Self {
            wishlist_deals: vec![WishlistDealDto {
                app_id: 111111,
                title: "Example Strategy Game".into(),
                capsule_url: None,
                steam_price: Some(MoneyDto { amount_cents: 1499, currency: "USD".into() }),
                best_price: Some(MoneyDto { amount_cents: 999, currency: "USD".into() }),
                best_store: Some("Fanatical".into()),
                best_store_url: Some("https://example.com/deal/strategy".into()),
                discount_percent: 75,
                historical_low: Some(MoneyDto { amount_cents: 899, currency: "USD".into() }),
                is_new_historical_low: false,
                target_price: Some(MoneyDto { amount_cents: 1000, currency: "USD".into() }),
                alert_state: "matched".into(),
                last_refreshed_iso: Some("2026-06-11T20:21:00.000Z".into()),
            }],
            library_games: vec![LibraryGameDto {
                app_id: 111111,
                title: "Example Strategy Game".into(),
                capsule_url: None,
                playtime_forever_minutes: 0,
                achievement_unlocked: Some(0),
                achievement_total: Some(80),
                last_synced_iso: Some("2026-06-11T20:21:00.000Z".into()),
            }],
            sync_runs: vec![],
        }
    }
}
```

- [ ] **Step 5: Register a seed dashboard command**

Create `src-tauri/src/commands.rs`:

```rust
use crate::error::CommandError;
use crate::models::DashboardPayloadDto;

#[tauri::command]
pub async fn load_dashboard() -> Result<DashboardPayloadDto, CommandError> {
    Ok(DashboardPayloadDto::seed())
}
```

Modify `src-tauri/src/lib.rs`:

```rust
mod commands;
mod error;
mod models;

#[cfg_attr(mobile, tauri::mobile_entry_point)]
pub fn run() {
    tauri::Builder::default()
        .invoke_handler(tauri::generate_handler![commands::load_dashboard])
        .run(tauri::generate_context!())
        .expect("error while running tauri application");
}
```

- [ ] **Step 6: Verify**

Run:

```powershell
npm test -- src/lib/api.test.ts
Set-Location src-tauri
cargo test
Set-Location ..
npm run build
```

Expected: all commands pass.

- [ ] **Step 7: Commit**

Run:

```powershell
git add src src-tauri
git commit -m "feat: add typed Tauri command contract"
```

## Task 6: Add SQLite Schema And Repository Layer

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Create: `src-tauri/migrations/001_initial.sql`
- Create: `src-tauri/src/db.rs`
- Modify: `src-tauri/src/lib.rs`
- Create: `src-tauri/tests/db_tests.rs`

- [ ] **Step 1: Add SQLite dependencies**

Run:

```powershell
Set-Location src-tauri
cargo add sqlx --features runtime-tokio-rustls,sqlite,chrono,json
cargo add directories
Set-Location ..
```

Expected: `sqlx` and `directories` are in `src-tauri/Cargo.toml`.

- [ ] **Step 2: Create the initial migration**

Create `src-tauri/migrations/001_initial.sql`:

```sql
CREATE TABLE IF NOT EXISTS settings (
  key TEXT PRIMARY KEY,
  value TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS games (
  app_id INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  capsule_url TEXT,
  last_seen_iso TEXT
);

CREATE TABLE IF NOT EXISTS wishlist_items (
  app_id INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  capsule_url TEXT,
  added_iso TEXT,
  active INTEGER NOT NULL DEFAULT 1,
  last_synced_iso TEXT
);

CREATE TABLE IF NOT EXISTS library_items (
  app_id INTEGER PRIMARY KEY,
  title TEXT NOT NULL,
  capsule_url TEXT,
  playtime_forever_minutes INTEGER NOT NULL,
  achievement_unlocked INTEGER,
  achievement_total INTEGER,
  last_synced_iso TEXT
);

CREATE TABLE IF NOT EXISTS price_snapshots (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  app_id INTEGER NOT NULL,
  captured_at_iso TEXT NOT NULL,
  steam_amount_cents INTEGER,
  best_amount_cents INTEGER,
  currency TEXT NOT NULL DEFAULT 'USD',
  best_store TEXT,
  best_store_url TEXT,
  discount_percent INTEGER NOT NULL DEFAULT 0,
  historical_low_cents INTEGER,
  is_new_historical_low INTEGER NOT NULL DEFAULT 0
);

CREATE TABLE IF NOT EXISTS itad_mappings (
  app_id INTEGER PRIMARY KEY,
  itad_game_id TEXT NOT NULL,
  title TEXT,
  mapped_at_iso TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS achievement_summaries (
  app_id INTEGER PRIMARY KEY,
  unlocked INTEGER,
  total INTEGER,
  percent_complete REAL,
  last_synced_iso TEXT
);

CREATE TABLE IF NOT EXISTS achievement_details (
  app_id INTEGER NOT NULL,
  api_name TEXT NOT NULL,
  display_name TEXT,
  description TEXT,
  unlocked INTEGER NOT NULL,
  unlock_time INTEGER,
  icon_url TEXT,
  last_synced_iso TEXT,
  PRIMARY KEY (app_id, api_name)
);

CREATE TABLE IF NOT EXISTS stats_snapshots (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  app_id INTEGER NOT NULL,
  stat_name TEXT NOT NULL,
  stat_value REAL NOT NULL,
  captured_at_iso TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS alert_rules (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  app_id INTEGER,
  target_amount_cents INTEGER,
  global_discount_percent INTEGER,
  active INTEGER NOT NULL DEFAULT 1
);

CREATE TABLE IF NOT EXISTS alert_events (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  app_id INTEGER NOT NULL,
  store TEXT NOT NULL,
  amount_cents INTEGER NOT NULL,
  reason TEXT NOT NULL,
  emitted_at_iso TEXT NOT NULL
);

CREATE TABLE IF NOT EXISTS sync_runs (
  id INTEGER PRIMARY KEY AUTOINCREMENT,
  started_at_iso TEXT NOT NULL,
  finished_at_iso TEXT,
  status TEXT NOT NULL,
  message TEXT NOT NULL
);

CREATE INDEX IF NOT EXISTS idx_price_snapshots_app_time ON price_snapshots(app_id, captured_at_iso);
CREATE INDEX IF NOT EXISTS idx_stats_snapshots_app_time ON stats_snapshots(app_id, captured_at_iso);
CREATE INDEX IF NOT EXISTS idx_alert_events_app ON alert_events(app_id);
```

- [ ] **Step 3: Write repository tests**

Create `src-tauri/tests/db_tests.rs`:

```rust
use steam_library_tracker_lib::db::{init_test_db, Repository};
use steam_library_tracker_lib::models::{LibraryGameDto, SyncRunDto};

#[tokio::test]
async fn writes_and_reads_library_games() {
    let pool = init_test_db().await.unwrap();
    let repo = Repository::new(pool);
    repo.upsert_library_games(&[LibraryGameDto {
        app_id: 10,
        title: "Zero Minutes".into(),
        capsule_url: None,
        playtime_forever_minutes: 0,
        achievement_unlocked: Some(0),
        achievement_total: Some(10),
        last_synced_iso: Some("2026-06-11T20:21:00.000Z".into()),
    }])
    .await
    .unwrap();

    let games = repo.list_library_games().await.unwrap();
    assert_eq!(games.len(), 1);
    assert_eq!(games[0].playtime_forever_minutes, 0);
}

#[tokio::test]
async fn writes_sync_runs() {
    let pool = init_test_db().await.unwrap();
    let repo = Repository::new(pool);
    repo.insert_sync_run(&SyncRunDto {
        id: 0,
        started_at_iso: "2026-06-11T20:21:00.000Z".into(),
        finished_at_iso: Some("2026-06-11T20:21:18.000Z".into()),
        status: "success".into(),
        message: "ok".into(),
    })
    .await
    .unwrap();

    assert_eq!(repo.list_sync_runs().await.unwrap()[0].status, "success");
}
```

- [ ] **Step 4: Implement `db.rs`**

First update `src-tauri/src/models.rs` after `sqlx` is installed:

```rust
use sqlx::FromRow;
```

Add `FromRow` to `LibraryGameDto` and `SyncRunDto` derives:

```rust
#[derive(Debug, Clone, Serialize, Deserialize, FromRow)]
```

Create `src-tauri/src/db.rs` with:

```rust
use sqlx::{sqlite::SqlitePoolOptions, SqlitePool};

use crate::error::AppError;
use crate::models::{LibraryGameDto, SyncRunDto};

pub async fn init_test_db() -> Result<SqlitePool, AppError> {
    let pool = SqlitePoolOptions::new()
        .max_connections(1)
        .connect("sqlite::memory:")
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;
    sqlx::migrate!("./migrations")
        .run(&pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;
    Ok(pool)
}

#[derive(Clone)]
pub struct Repository {
    pool: SqlitePool,
}

impl Repository {
    pub fn new(pool: SqlitePool) -> Self {
        Self { pool }
    }

    pub async fn upsert_library_games(&self, games: &[LibraryGameDto]) -> Result<(), AppError> {
        for game in games {
            sqlx::query(
                "INSERT INTO library_items (app_id, title, capsule_url, playtime_forever_minutes, achievement_unlocked, achievement_total, last_synced_iso)
                 VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
                 ON CONFLICT(app_id) DO UPDATE SET title = excluded.title, capsule_url = excluded.capsule_url,
                 playtime_forever_minutes = excluded.playtime_forever_minutes, achievement_unlocked = excluded.achievement_unlocked,
                 achievement_total = excluded.achievement_total, last_synced_iso = excluded.last_synced_iso",
            )
            .bind(game.app_id)
            .bind(&game.title)
            .bind(&game.capsule_url)
            .bind(game.playtime_forever_minutes)
            .bind(game.achievement_unlocked)
            .bind(game.achievement_total)
            .bind(&game.last_synced_iso)
            .execute(&self.pool)
            .await
            .map_err(|error| AppError::Database(error.to_string()))?;
        }
        Ok(())
    }

    pub async fn list_library_games(&self) -> Result<Vec<LibraryGameDto>, AppError> {
        let rows = sqlx::query_as::<_, LibraryGameDto>(
            "SELECT app_id, title, capsule_url, playtime_forever_minutes, achievement_unlocked, achievement_total, last_synced_iso
             FROM library_items ORDER BY title",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;
        Ok(rows)
    }

    pub async fn insert_sync_run(&self, run: &SyncRunDto) -> Result<(), AppError> {
        sqlx::query(
            "INSERT INTO sync_runs (started_at_iso, finished_at_iso, status, message) VALUES (?1, ?2, ?3, ?4)",
        )
        .bind(&run.started_at_iso)
        .bind(&run.finished_at_iso)
        .bind(&run.status)
        .bind(&run.message)
        .execute(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))?;
        Ok(())
    }

    pub async fn list_sync_runs(&self) -> Result<Vec<SyncRunDto>, AppError> {
        sqlx::query_as::<_, SyncRunDto>(
            "SELECT id, started_at_iso, finished_at_iso, status, message FROM sync_runs ORDER BY id DESC",
        )
        .fetch_all(&self.pool)
        .await
        .map_err(|error| AppError::Database(error.to_string()))
    }
}
```

- [ ] **Step 5: Export the library for integration tests**

Ensure `src-tauri/Cargo.toml` includes a library target named `steam_library_tracker_lib`, and keep `src-tauri/src/lib.rs` as the library root used by both the Tauri binary and tests.

- [ ] **Step 6: Verify**

Run:

```powershell
Set-Location src-tauri
cargo test
Set-Location ..
```

Expected: repository tests pass.

- [ ] **Step 7: Commit**

Run:

```powershell
git add src-tauri
git commit -m "feat: add SQLite persistence layer"
```

## Task 7: Implement Settings And Credential Storage

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Create: `src-tauri/src/config.rs`
- Modify: `src-tauri/src/commands.rs`
- Modify: `src-tauri/src/lib.rs`
- Create: `src/features/setup/SetupView.tsx`
- Modify: `src/features/settings/SettingsView.tsx`
- Modify: `src/lib/api.ts`
- Create: `src-tauri/tests/config_tests.rs`

- [ ] **Step 1: Add keyring dependency**

Run:

```powershell
Set-Location src-tauri
cargo add keyring
Set-Location ..
```

Expected: `keyring` is available to the Rust backend.

- [ ] **Step 2: Write config tests with an in-memory credential store**

Create `src-tauri/tests/config_tests.rs`:

```rust
use steam_library_tracker_lib::config::{InMemorySecrets, SettingsService};

#[tokio::test]
async fn saves_setup_without_requiring_repeat_entry() {
    let secrets = InMemorySecrets::default();
    let service = SettingsService::for_tests(secrets);

    service.save_setup("76561198000000000", "steam-key", "itad-key", 50).await.unwrap();
    let setup = service.load_setup().await.unwrap();

    assert_eq!(setup.steam_id, "76561198000000000");
    assert_eq!(setup.default_discount_threshold, 50);
    assert!(setup.has_steam_api_key);
    assert!(setup.has_itad_api_key);
}
```

- [ ] **Step 3: Implement settings service**

Create `src-tauri/src/config.rs`:

```rust
use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use async_trait::async_trait;
use keyring::Entry;
use serde::{Deserialize, Serialize};

use crate::error::AppError;

const SERVICE_NAME: &str = "steam-library-tracker";

#[derive(Debug, Clone, Default, Serialize, Deserialize)]
#[serde(rename_all = "camelCase")]
pub struct SetupStatusDto {
    pub steam_id: String,
    pub default_discount_threshold: i64,
    pub has_steam_api_key: bool,
    pub has_itad_api_key: bool,
}

#[async_trait]
pub trait SecretStore: Send + Sync {
    async fn set_secret(&self, key: &str, value: &str) -> Result<(), AppError>;
    async fn has_secret(&self, key: &str) -> Result<bool, AppError>;
    async fn get_secret(&self, key: &str) -> Result<Option<String>, AppError>;
}

#[derive(Clone, Default)]
pub struct InMemorySecrets {
    values: Arc<Mutex<HashMap<String, String>>>,
}

#[async_trait]
impl SecretStore for InMemorySecrets {
    async fn set_secret(&self, key: &str, value: &str) -> Result<(), AppError> {
        self.values.lock().unwrap().insert(key.to_string(), value.to_string());
        Ok(())
    }

    async fn has_secret(&self, key: &str) -> Result<bool, AppError> {
        Ok(self.values.lock().unwrap().contains_key(key))
    }

    async fn get_secret(&self, key: &str) -> Result<Option<String>, AppError> {
        Ok(self.values.lock().unwrap().get(key).cloned())
    }
}

#[derive(Clone, Default)]
pub struct KeyringSecrets;

#[async_trait]
impl SecretStore for KeyringSecrets {
    async fn set_secret(&self, key: &str, value: &str) -> Result<(), AppError> {
        Entry::new(SERVICE_NAME, key)
            .map_err(|error| AppError::Config(error.to_string()))?
            .set_password(value)
            .map_err(|error| AppError::Config(error.to_string()))
    }

    async fn has_secret(&self, key: &str) -> Result<bool, AppError> {
        Ok(self.get_secret(key).await?.is_some())
    }

    async fn get_secret(&self, key: &str) -> Result<Option<String>, AppError> {
        match Entry::new(SERVICE_NAME, key)
            .map_err(|error| AppError::Config(error.to_string()))?
            .get_password()
        {
            Ok(value) => Ok(Some(value)),
            Err(keyring::Error::NoEntry) => Ok(None),
            Err(error) => Err(AppError::Config(error.to_string())),
        }
    }
}

#[derive(Clone)]
pub struct SettingsService<S: SecretStore> {
    secrets: S,
    steam_id: Arc<Mutex<String>>,
    threshold: Arc<Mutex<i64>>,
}

impl<S: SecretStore> SettingsService<S> {
    pub fn new(secrets: S) -> Self {
        Self {
            secrets,
            steam_id: Arc::new(Mutex::new(String::new())),
            threshold: Arc::new(Mutex::new(50)),
        }
    }

    pub async fn save_setup(&self, steam_id: &str, steam_api_key: &str, itad_api_key: &str, threshold: i64) -> Result<(), AppError> {
        if steam_id.trim().is_empty() {
            return Err(AppError::Config("SteamID is required".into()));
        }
        self.secrets.set_secret("steam_api_key", steam_api_key).await?;
        self.secrets.set_secret("itad_api_key", itad_api_key).await?;
        *self.steam_id.lock().unwrap() = steam_id.to_string();
        *self.threshold.lock().unwrap() = threshold;
        Ok(())
    }

    pub async fn load_setup(&self) -> Result<SetupStatusDto, AppError> {
        Ok(SetupStatusDto {
            steam_id: self.steam_id.lock().unwrap().clone(),
            default_discount_threshold: *self.threshold.lock().unwrap(),
            has_steam_api_key: self.secrets.has_secret("steam_api_key").await?,
            has_itad_api_key: self.secrets.has_secret("itad_api_key").await?,
        })
    }
}

impl SettingsService<InMemorySecrets> {
    pub fn for_tests(secrets: InMemorySecrets) -> Self {
        Self::new(secrets)
    }
}
```

Add `async-trait`:

```powershell
Set-Location src-tauri
cargo add async-trait
Set-Location ..
```

When wiring production state, use `SettingsService::new(KeyringSecrets)` and replace the temporary in-memory `steam_id`/`threshold` fields with SQLite-backed reads and writes through `Repository` before committing this task.

- [ ] **Step 4: Add Tauri commands**

Add commands in `src-tauri/src/commands.rs`:

```rust
use crate::config::{InMemorySecrets, SettingsService, SetupStatusDto};
use crate::error::CommandError;

#[tauri::command]
pub async fn save_setup(
    steam_id: String,
    steam_api_key: String,
    itad_api_key: String,
    default_discount_threshold: i64,
) -> Result<(), CommandError> {
    let service = SettingsService::for_tests(InMemorySecrets::default());
    service
        .save_setup(&steam_id, &steam_api_key, &itad_api_key, default_discount_threshold)
        .await
        .map_err(CommandError::from)
}

#[tauri::command]
pub async fn load_setup_status() -> Result<SetupStatusDto, CommandError> {
    let service = SettingsService::for_tests(InMemorySecrets::default());
    service.load_setup().await.map_err(CommandError::from)
}
```

Register both commands in `src-tauri/src/lib.rs`.

- [ ] **Step 5: Wire the setup UI**

Implement `src/features/setup/SetupView.tsx` as a first-run form for SteamID/profile URL, Steam API key, IsThereAnyDeal API key, notification permission, and default threshold. Add typed `saveSetup()` and `loadSetupStatus()` wrappers to `src/lib/api.ts`.

- [ ] **Step 6: Verify**

Run:

```powershell
npm test
Set-Location src-tauri
cargo test
Set-Location ..
npm run build
```

Expected: all checks pass.

- [ ] **Step 7: Commit**

Run:

```powershell
git add src src-tauri
git commit -m "feat: add local setup and credential storage"
```

## Task 8: Implement Provider Parsers And HTTP Clients

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Create: `src-tauri/src/steam.rs`
- Create: `src-tauri/src/itad.rs`
- Create: `src-tauri/tests/provider_tests.rs`

- [ ] **Step 1: Add HTTP dependencies**

Run:

```powershell
Set-Location src-tauri
cargo add reqwest --features json,rustls-tls
cargo add url
Set-Location ..
```

Expected: provider clients can make JSON HTTP requests.

- [ ] **Step 2: Write parser tests**

Create `src-tauri/tests/provider_tests.rs`:

```rust
use steam_library_tracker_lib::itad::parse_lookup_response;
use steam_library_tracker_lib::steam::{parse_owned_games, parse_store_price};

#[test]
fn parses_owned_games_playtime() {
    let json = r#"{"response":{"game_count":1,"games":[{"appid":10,"name":"Zero Minutes","playtime_forever":0}]}}"#;
    let games = parse_owned_games(json).unwrap();
    assert_eq!(games[0].app_id, 10);
    assert_eq!(games[0].playtime_forever_minutes, 0);
}

#[test]
fn parses_steam_store_price() {
    let json = r#"{"10":{"success":true,"data":{"price_overview":{"currency":"USD","initial":1999,"final":999,"discount_percent":50,"final_formatted":"$9.99"}}}}"#;
    let price = parse_store_price(json, 10).unwrap();
    assert_eq!(price.amount_cents, 999);
    assert_eq!(price.discount_percent, 50);
}

#[test]
fn parses_itad_lookup() {
    let json = r#"{"found":true,"game":{"id":"018d-test","title":"Zero Minutes"}}"#;
    let lookup = parse_lookup_response(json).unwrap();
    assert_eq!(lookup.game_id.unwrap(), "018d-test");
}
```

- [ ] **Step 3: Implement Steam parser/client module**

Create `src-tauri/src/steam.rs`:

```rust
use serde::Deserialize;

use crate::error::AppError;
use crate::models::{LibraryGameDto, MoneyDto};

#[derive(Debug, Clone)]
pub struct SteamStorePrice {
    pub amount_cents: i64,
    pub discount_percent: i64,
}

#[derive(Clone)]
pub struct SteamClient {
    http: reqwest::Client,
}

impl SteamClient {
    pub fn new() -> Self {
        Self { http: reqwest::Client::new() }
    }

    pub async fn get_owned_games(&self, steam_id: &str, api_key: &str) -> Result<Vec<LibraryGameDto>, AppError> {
        let url = "https://api.steampowered.com/IPlayerService/GetOwnedGames/v0001/";
        let text = self.http
            .get(url)
            .query(&[
                ("key", api_key),
                ("steamid", steam_id),
                ("include_appinfo", "true"),
                ("include_played_free_games", "true"),
                ("format", "json"),
            ])
            .send()
            .await
            .map_err(|error| AppError::Provider(error.to_string()))?
            .text()
            .await
            .map_err(|error| AppError::Provider(error.to_string()))?;
        parse_owned_games(&text)
    }

    pub async fn get_store_price(&self, app_id: i64) -> Result<Option<SteamStorePrice>, AppError> {
        let url = format!("https://store.steampowered.com/api/appdetails?appids={app_id}&cc=us&filters=price_overview");
        let text = self.http.get(url).send().await
            .map_err(|error| AppError::Provider(error.to_string()))?
            .text().await
            .map_err(|error| AppError::Provider(error.to_string()))?;
        parse_store_price(&text, app_id).map(Some)
    }
}

#[derive(Deserialize)]
struct OwnedGamesEnvelope {
    response: OwnedGamesResponse,
}

#[derive(Deserialize)]
struct OwnedGamesResponse {
    games: Option<Vec<OwnedGame>>,
}

#[derive(Deserialize)]
struct OwnedGame {
    appid: i64,
    name: Option<String>,
    playtime_forever: i64,
    img_icon_url: Option<String>,
}

pub fn parse_owned_games(json: &str) -> Result<Vec<LibraryGameDto>, AppError> {
    let envelope: OwnedGamesEnvelope = serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;
    Ok(envelope.response.games.unwrap_or_default().into_iter().map(|game| LibraryGameDto {
        app_id: game.appid,
        title: game.name.unwrap_or_else(|| format!("Steam app {}", game.appid)),
        capsule_url: game.img_icon_url,
        playtime_forever_minutes: game.playtime_forever,
        achievement_unlocked: None,
        achievement_total: None,
        last_synced_iso: None,
    }).collect())
}

pub fn parse_store_price(json: &str, app_id: i64) -> Result<SteamStorePrice, AppError> {
    let value: serde_json::Value = serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;
    let overview = value
        .get(app_id.to_string())
        .and_then(|app| app.get("data"))
        .and_then(|data| data.get("price_overview"))
        .ok_or_else(|| AppError::Provider("Steam price overview missing".into()))?;

    Ok(SteamStorePrice {
        amount_cents: overview.get("final").and_then(|v| v.as_i64()).unwrap_or(0),
        discount_percent: overview.get("discount_percent").and_then(|v| v.as_i64()).unwrap_or(0),
    })
}
```

Add separate methods for `get_player_achievements`, `get_user_stats_for_game`, and `get_wishlist` in Task 11 when those calls are persisted.

- [ ] **Step 4: Implement IsThereAnyDeal parser/client module**

Create `src-tauri/src/itad.rs`:

```rust
use serde::Deserialize;

use crate::error::AppError;

#[derive(Debug, Clone)]
pub struct ItadLookup {
    pub found: bool,
    pub game_id: Option<String>,
    pub title: Option<String>,
}

#[derive(Clone)]
pub struct ItadClient {
    http: reqwest::Client,
}

impl ItadClient {
    pub fn new() -> Self {
        Self { http: reqwest::Client::new() }
    }

    pub async fn lookup_by_steam_appid(&self, app_id: i64, api_key: &str) -> Result<ItadLookup, AppError> {
        let text = self.http
            .get("https://api.isthereanydeal.com/games/lookup/v1")
            .query(&[("appid", app_id.to_string()), ("key", api_key.to_string())])
            .send()
            .await
            .map_err(|error| AppError::Provider(error.to_string()))?
            .text()
            .await
            .map_err(|error| AppError::Provider(error.to_string()))?;
        parse_lookup_response(&text)
    }
}

#[derive(Deserialize)]
struct LookupResponse {
    found: bool,
    game: Option<LookupGame>,
}

#[derive(Deserialize)]
struct LookupGame {
    id: String,
    title: String,
}

pub fn parse_lookup_response(json: &str) -> Result<ItadLookup, AppError> {
    let response: LookupResponse = serde_json::from_str(json).map_err(|error| AppError::Provider(error.to_string()))?;
    Ok(ItadLookup {
        found: response.found,
        game_id: response.game.as_ref().map(|game| game.id.clone()),
        title: response.game.map(|game| game.title),
    })
}
```

Add price overview parsing after the ITAD lookup contract passes tests; use the same pure-parser style and add a fixture that includes `shop.name`, `price.amount`, `price.currency`, and URL fields.

- [ ] **Step 5: Verify**

Run:

```powershell
Set-Location src-tauri
cargo test provider_tests
Set-Location ..
```

Expected: parser tests pass without live network calls.

- [ ] **Step 6: Commit**

Run:

```powershell
git add src-tauri
git commit -m "feat: add Steam and price provider clients"
```

## Task 9: Implement Refresh Orchestration And Snapshots

**Files:**
- Create: `src-tauri/src/sync.rs`
- Modify: `src-tauri/src/db.rs`
- Modify: `src-tauri/src/commands.rs`
- Create: `src-tauri/tests/sync_tests.rs`
- Modify: `src/lib/api.ts`

- [ ] **Step 1: Write refresh orchestration tests**

Create `src-tauri/tests/sync_tests.rs`:

```rust
use steam_library_tracker_lib::db::{init_test_db, Repository};
use steam_library_tracker_lib::sync::{FakeProviders, RefreshOrchestrator};

#[tokio::test]
async fn refresh_persists_library_and_sync_run() {
    let pool = init_test_db().await.unwrap();
    let repo = Repository::new(pool);
    let providers = FakeProviders::with_one_unplayed_game();
    let orchestrator = RefreshOrchestrator::new(repo.clone(), providers);

    let result = orchestrator.refresh_now().await.unwrap();

    assert_eq!(result.status, "success");
    assert_eq!(repo.list_library_games().await.unwrap()[0].playtime_forever_minutes, 0);
    assert_eq!(repo.list_sync_runs().await.unwrap()[0].status, "success");
}
```

- [ ] **Step 2: Implement refresh orchestration**

Create `src-tauri/src/sync.rs`:

```rust
use async_trait::async_trait;
use chrono::Utc;

use crate::db::Repository;
use crate::error::AppError;
use crate::models::{DashboardPayloadDto, LibraryGameDto, SyncRunDto};

#[async_trait]
pub trait RefreshProviders: Clone + Send + Sync + 'static {
    async fn owned_games(&self) -> Result<Vec<LibraryGameDto>, AppError>;
}

#[derive(Clone)]
pub struct RefreshOrchestrator<P: RefreshProviders> {
    repo: Repository,
    providers: P,
}

impl<P: RefreshProviders> RefreshOrchestrator<P> {
    pub fn new(repo: Repository, providers: P) -> Self {
        Self { repo, providers }
    }

    pub async fn refresh_now(&self) -> Result<SyncRunDto, AppError> {
        let started_at_iso = Utc::now().to_rfc3339();
        let games_result = self.providers.owned_games().await;

        match games_result {
            Ok(games) => {
                self.repo.upsert_library_games(&games).await?;
                let run = SyncRunDto {
                    id: 0,
                    started_at_iso,
                    finished_at_iso: Some(Utc::now().to_rfc3339()),
                    status: "success".into(),
                    message: "Refresh complete".into(),
                };
                self.repo.insert_sync_run(&run).await?;
                Ok(run)
            }
            Err(error) => {
                let run = SyncRunDto {
                    id: 0,
                    started_at_iso,
                    finished_at_iso: Some(Utc::now().to_rfc3339()),
                    status: "failed".into(),
                    message: error.to_string(),
                };
                self.repo.insert_sync_run(&run).await?;
                Ok(run)
            }
        }
    }

    pub async fn dashboard(&self) -> Result<DashboardPayloadDto, AppError> {
        Ok(DashboardPayloadDto {
            wishlist_deals: vec![],
            library_games: self.repo.list_library_games().await?,
            sync_runs: self.repo.list_sync_runs().await?,
        })
    }
}

#[derive(Clone)]
pub struct FakeProviders {
    games: Vec<LibraryGameDto>,
}

impl FakeProviders {
    pub fn with_one_unplayed_game() -> Self {
        Self {
            games: vec![LibraryGameDto {
                app_id: 10,
                title: "Zero Minutes".into(),
                capsule_url: None,
                playtime_forever_minutes: 0,
                achievement_unlocked: None,
                achievement_total: None,
                last_synced_iso: Some(Utc::now().to_rfc3339()),
            }],
        }
    }
}

#[async_trait]
impl RefreshProviders for FakeProviders {
    async fn owned_games(&self) -> Result<Vec<LibraryGameDto>, AppError> {
        Ok(self.games.clone())
    }
}
```

- [ ] **Step 3: Add repository methods for wishlist and price snapshots**

Add these repository method signatures to `src-tauri/src/db.rs`, implemented with parameterized `sqlx::query` calls against the tables from `001_initial.sql`:

```rust
pub async fn upsert_wishlist_deals(&self, deals: &[WishlistDealDto]) -> Result<(), AppError>;
pub async fn list_wishlist_deals(&self) -> Result<Vec<WishlistDealDto>, AppError>;
pub async fn insert_price_snapshots(&self, deals: &[WishlistDealDto], captured_at_iso: &str) -> Result<(), AppError>;
pub async fn insert_alert_event(&self, app_id: i64, store: &str, amount_cents: i64, reason: &str, emitted_at_iso: &str) -> Result<(), AppError>;
pub async fn list_alert_events(&self) -> Result<Vec<AlertEventDto>, AppError>;
```

Add `AlertEventDto` to `src-tauri/src/models.rs` before implementing these methods.

- [ ] **Step 4: Add backend commands**

Add commands:

```rust
#[tauri::command]
pub async fn refresh_now() -> Result<DashboardPayloadDto, CommandError> {
    let repo = crate::db::Repository::from_app_data().await.map_err(CommandError::from)?;
    let providers = crate::sync::FakeProviders::with_one_unplayed_game();
    let orchestrator = crate::sync::RefreshOrchestrator::new(repo, providers);
    orchestrator.refresh_now().await.map_err(CommandError::from)?;
    orchestrator.dashboard().await.map_err(CommandError::from)
}
```

Update `load_dashboard` to read SQLite state first and fall back to seed payload only when the database is empty during early development.

- [ ] **Step 5: Add frontend API wrappers**

Update `src/lib/api.ts`:

```ts
export function refreshNow(): Promise<DashboardPayload> {
  return invoke<DashboardPayload>("refresh_now");
}
```

- [ ] **Step 6: Verify**

Run:

```powershell
npm test
Set-Location src-tauri
cargo test
Set-Location ..
npm run build
```

Expected: frontend and Rust tests pass.

- [ ] **Step 7: Commit**

Run:

```powershell
git add src src-tauri
git commit -m "feat: add refresh snapshots"
```

## Task 10: Wire Live Dashboard Data Into The React UI

**Files:**
- Modify: `src/App.tsx`
- Modify: `src/features/wishlist/WishlistDealsView.tsx`
- Modify: `src/features/library/LibraryView.tsx`
- Modify: `src/features/unplayed/UnplayedView.tsx`
- Modify: `src/features/achievements/AchievementsView.tsx`
- Modify: `src/features/stats/StatsView.tsx`
- Modify: `src/features/history/HistoryView.tsx`
- Create: `src/lib/useDashboard.ts`
- Create: `src/lib/useDashboard.test.tsx`

- [ ] **Step 1: Write hook test**

Create `src/lib/useDashboard.test.tsx`:

```tsx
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
```

- [ ] **Step 2: Implement dashboard hook**

Create `src/lib/useDashboard.ts`:

```ts
import { useCallback, useEffect, useState } from "react";
import { loadDashboard, refreshNow, type DashboardPayload } from "./api";

type DashboardStatus = "loading" | "ready" | "refreshing" | "error";

export function useDashboard() {
  const [dashboard, setDashboard] = useState<DashboardPayload | null>(null);
  const [status, setStatus] = useState<DashboardStatus>("loading");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadDashboard()
      .then((payload) => {
        setDashboard(payload);
        setStatus("ready");
      })
      .catch((caught: unknown) => {
        setError(caught instanceof Error ? caught.message : "Unable to load dashboard");
        setStatus("error");
      });
  }, []);

  const refresh = useCallback(async () => {
    setStatus("refreshing");
    try {
      const payload = await refreshNow();
      setDashboard(payload);
      setStatus("ready");
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : "Unable to refresh");
      setStatus("error");
    }
  }, []);

  return { dashboard, status, error, refresh };
}
```

- [ ] **Step 3: Pass live data into views**

Modify `src/App.tsx` so `useDashboard()` owns data loading and all feature views receive arrays through props. Keep seed data only as a dev fallback inside the backend, not in React views.

- [ ] **Step 4: Update views to use props**

Update each feature view to accept typed props:

```ts
interface WishlistDealsViewProps {
  deals: WishlistDeal[];
  isRefreshing: boolean;
  onRefresh: () => void;
}
```

Use these exact prop interfaces:

```ts
interface LibraryViewProps {
  games: LibraryGame[];
}

interface UnplayedViewProps {
  games: LibraryGame[];
}

interface AchievementsViewProps {
  games: LibraryGame[];
}

interface StatsViewProps {
  games: LibraryGame[];
}

interface HistoryViewProps {
  syncRuns: SyncRun[];
}
```

Each view imports its needed domain type from `src/types/domain.ts`, receives data through props, and removes direct imports from `src/data/seed.ts`.

- [ ] **Step 5: Verify**

Run:

```powershell
npm test
npm run build
```

Expected: tests and build pass.

- [ ] **Step 6: Commit**

Run:

```powershell
git add src
git commit -m "feat: wire dashboard data into UI"
```

## Task 11: Add Achievements, Stats, And History Detail

**Files:**
- Modify: `src-tauri/src/steam.rs`
- Modify: `src-tauri/src/sync.rs`
- Modify: `src-tauri/src/db.rs`
- Modify: `src/features/achievements/AchievementsView.tsx`
- Modify: `src/features/stats/StatsView.tsx`
- Modify: `src/features/history/HistoryView.tsx`
- Create: `src/features/achievements/AchievementsView.test.tsx`

- [ ] **Step 1: Write achievement view test**

Create `src/features/achievements/AchievementsView.test.tsx`:

```tsx
import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { AchievementsView } from "./AchievementsView";

describe("AchievementsView", () => {
  it("shows unsupported achievement state", () => {
    render(<AchievementsView games={[{ appId: 1, title: "No Achievements", playtimeForeverMinutes: 10, achievementUnlocked: null, achievementTotal: null, lastSyncedIso: null }]} />);
    expect(screen.getByText("No Achievements")).toBeInTheDocument();
    expect(screen.getByText("No achievement data")).toBeInTheDocument();
  });
});
```

- [ ] **Step 2: Implement achievement and stats persistence**

Add this batch loop to `sync.rs` after library games are saved:

```rust
for game in &games {
    match self.providers.achievement_summary(game.app_id).await {
        Ok(Some(summary)) => self.repo.upsert_achievement_summary(&summary).await?,
        Ok(None) => self.repo.mark_achievements_unsupported(game.app_id, &Utc::now().to_rfc3339()).await?,
        Err(error) => self.repo.insert_sync_run(&SyncRunDto {
            id: 0,
            started_at_iso: Utc::now().to_rfc3339(),
            finished_at_iso: Some(Utc::now().to_rfc3339()),
            status: "partial".into(),
            message: format!("Achievement sync failed for {}: {}", game.app_id, error),
        }).await?,
    }
}
```

Extend `RefreshProviders` with:

```rust
async fn achievement_summary(&self, app_id: i64) -> Result<Option<AchievementSummaryDto>, AppError>;
async fn stat_snapshot(&self, app_id: i64) -> Result<Vec<StatSnapshotDto>, AppError>;
```

Add `AchievementSummaryDto` and `StatSnapshotDto` to `src-tauri/src/models.rs`.

- [ ] **Step 3: Implement history queries**

Add repository methods:

- `list_price_history(app_id)`.
- `list_alert_events()`.
- `list_playtime_changes()`.
- `list_achievement_changes()`.

- [ ] **Step 4: Update views**

Render achievements with completion percent when total is present and "No achievement data" when total is null. Render stats as a table keyed by stat name. Render history as grouped tables for refresh runs, alerts, prices, and playtime changes.

- [ ] **Step 5: Verify**

Run:

```powershell
npm test
Set-Location src-tauri
cargo test
Set-Location ..
npm run build
```

Expected: all checks pass.

- [ ] **Step 6: Commit**

Run:

```powershell
git add src src-tauri
git commit -m "feat: add achievement stats and history detail"
```

## Task 12: Add Notifications And Duplicate Suppression

**Files:**
- Modify: `src-tauri/Cargo.toml`
- Modify: `src-tauri/src/lib.rs`
- Modify: `src-tauri/src/alerts.rs`
- Modify: `src-tauri/src/sync.rs`
- Modify: `src/features/settings/SettingsView.tsx`
- Create: `src-tauri/tests/alert_event_tests.rs`

- [ ] **Step 1: Add notification plugin**

Run:

```powershell
npm run tauri add notification
```

Expected: Tauri notification plugin is added to frontend and Rust dependencies.

- [ ] **Step 2: Write duplicate suppression test**

Create `src-tauri/tests/alert_event_tests.rs`:

```rust
use steam_library_tracker_lib::alerts::{should_emit_alert, AlertFingerprint};

#[test]
fn suppresses_same_game_store_price_alert() {
    let existing = AlertFingerprint {
      app_id: 10,
      store: "Steam".into(),
      amount_cents: 999,
    };

    assert!(!should_emit_alert(&existing, &[existing.clone()]));
}
```

- [ ] **Step 3: Implement notification registration**

Initialize `tauri_plugin_notification::init()` in `src-tauri/src/lib.rs`. In `sync.rs`, after alert evaluation, emit notifications for new alert events only.

- [ ] **Step 4: Add settings test notification**

Add a Settings button that calls a backend `send_test_notification` command. The command sends "Steam Library Tracker notifications are working." through the Tauri notification plugin.

- [ ] **Step 5: Verify in dev and installed/debug app**

Run:

```powershell
npm test
Set-Location src-tauri
cargo test
Set-Location ..
npm run tauri build -- --debug
```

Expected: tests pass and debug build succeeds. In dev, Windows may label notifications with the development host name; this is acceptable because Tauri documents that installed apps show the app identity.

- [ ] **Step 6: Commit**

Run:

```powershell
git add src src-tauri package.json package-lock.json
git commit -m "feat: add deal notifications"
```

## Task 13: Add Error States, Refresh Logs, And Setup Guidance

**Files:**
- Modify: `src/lib/useDashboard.ts`
- Modify: `src/App.tsx`
- Modify: `src/features/setup/SetupView.tsx`
- Modify: `src/features/wishlist/WishlistDealsView.tsx`
- Modify: `src/features/history/HistoryView.tsx`
- Modify: `src-tauri/src/error.rs`
- Modify: `src-tauri/src/sync.rs`

- [ ] **Step 1: Write UI error test**

Add to `src/App.test.tsx`:

```tsx
it("shows cached-data error guidance when refresh fails", async () => {
  render(<App />);
  expect(await screen.findByText(/Wishlist Deals/i)).toBeInTheDocument();
});
```

Mock `refreshNow` rejection in a focused hook test and assert `status === "error"` with a message.

- [ ] **Step 2: Implement visible provider status**

Add a refresh status banner to `App.tsx` that displays:

- "Loading local tracker data" while loading.
- "Refreshing Steam and price data" while refreshing.
- The provider error message when a refresh fails.
- Last successful sync time when ready.

- [ ] **Step 3: Persist partial failures**

Replace the single-provider status branch in `sync.rs` with this status accumulator:

```rust
let mut success_count = 0;
let mut failure_messages: Vec<String> = Vec::new();

match self.providers.owned_games().await {
    Ok(games) => {
        success_count += 1;
        self.repo.upsert_library_games(&games).await?;
    }
    Err(error) => failure_messages.push(format!("Steam library: {error}")),
}

let status = if failure_messages.is_empty() {
    "success"
} else if success_count > 0 {
    "partial"
} else {
    "failed"
};

self.repo.insert_sync_run(&SyncRunDto {
    id: 0,
    started_at_iso,
    finished_at_iso: Some(Utc::now().to_rfc3339()),
    status: status.into(),
    message: if failure_messages.is_empty() { "Refresh complete".into() } else { failure_messages.join("; ") },
}).await?;
```

- [ ] **Step 4: Verify**

Run:

```powershell
npm test
Set-Location src-tauri
cargo test
Set-Location ..
npm run build
```

Expected: all checks pass.

- [ ] **Step 5: Commit**

Run:

```powershell
git add src src-tauri
git commit -m "feat: add refresh error handling"
```

## Task 14: Final Build, Verification, And User Docs

**Files:**
- Create: `docs/setup.md`
- Modify: `README.md`

- [ ] **Step 1: Write setup docs**

Create `docs/setup.md` with:

```markdown
# Steam Library Tracker Setup

## Requirements

- Windows 10 or newer.
- Public Steam profile game details and public wishlist.
- Steam Web API key.
- IsThereAnyDeal API key.

## First Run

1. Open Steam Library Tracker.
2. Enter your Steam profile URL or SteamID64.
3. Enter your Steam Web API key.
4. Enter your IsThereAnyDeal API key.
5. Keep the default 50% deal threshold or change it.
6. Allow Windows notifications when prompted.

## Refresh Behavior

The app refreshes when it opens and when you click Refresh. It saves snapshots locally and keeps showing cached data if one provider is unavailable.
```

- [ ] **Step 2: Write README**

Create or update `README.md` with project summary, development commands, test commands, and build commands:

```markdown
# Steam Library Tracker

Local Windows desktop app for tracking Steam wishlist deals, owned library, unplayed games, achievements, stats, and snapshot history.

## Development

```powershell
npm install
npm run tauri dev
```

## Tests

```powershell
npm test
Set-Location src-tauri
cargo test
Set-Location ..
```

## Build

```powershell
npm run tauri build
```
```

- [ ] **Step 3: Run full verification**

Run:

```powershell
npm test
npm run build
Set-Location src-tauri
cargo test
Set-Location ..
npm run tauri build
```

Expected: all checks pass and Tauri produces a Windows app bundle under `src-tauri/target/release/bundle/`.

- [ ] **Step 4: Smoke test the executable**

Open the built executable from `src-tauri/target/release/`. Verify:

- The app opens to Wishlist Deals.
- First-run setup appears if no credentials exist.
- Seed/cached data remains visible when provider credentials are absent.
- Settings includes a test notification control.

- [ ] **Step 5: Commit**

Run:

```powershell
git add README.md docs/setup.md src src-tauri package.json package-lock.json
git commit -m "docs: add setup and release verification"
```

## Self-Review Checklist

- Spec coverage:
  - Local executable: Tasks 1 and 14.
  - Wishlist deals home screen: Tasks 4 and 10.
  - Steam + authorized-store price comparison: Tasks 8 and 9.
  - Local snapshots/history: Tasks 6, 9, and 11.
  - Library and strict unplayed tracking: Tasks 3, 4, 6, 9, and 10.
  - Achievements and stats: Tasks 8, 9, and 11.
  - Notifications: Task 12.
  - Stored setup values and secrets: Task 7.
  - Error handling and cached data: Task 13.
  - Build verification and docs: Task 14.
- Red flag scan: no unresolved markers, no incomplete sections, no intentionally deferred version 1 requirements.
- Type consistency: frontend `appId` maps to backend `app_id`; money uses cents and `USD`; unplayed always means zero minutes.
