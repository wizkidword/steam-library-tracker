import { useState } from "react";
import { AppShell, type AppSection } from "./components/AppShell";
import { AchievementsView } from "./features/achievements/AchievementsView";
import { HistoryView } from "./features/history/HistoryView";
import { LibraryView } from "./features/library/LibraryView";
import { GameSearchView } from "./features/search/GameSearchView";
import { SettingsView } from "./features/settings/SettingsView";
import { StatsView } from "./features/stats/StatsView";
import { UnplayedView } from "./features/unplayed/UnplayedView";
import { WishlistDealsView } from "./features/wishlist/WishlistDealsView";
import { useDashboard } from "./lib/useDashboard";
import "./styles.css";

export default function App() {
  const [activeSection, setActiveSection] = useState<AppSection>("wishlist");
  const { dashboard, error, refresh, status } = useDashboard();
  const wishlistDeals = dashboard?.wishlistDeals ?? [];
  const libraryGames = dashboard?.libraryGames ?? [];
  const syncRuns = dashboard?.syncRuns ?? [];
  const isRefreshing = status === "refreshing";
  const latestSync = syncRuns[0] ?? null;

  return (
    <AppShell activeSection={activeSection} onSectionChange={setActiveSection}>
      {status === "loading" && <div className="status-banner">Loading local tracker data</div>}
      {status === "refreshing" && <div className="status-banner">Refreshing Steam and price data</div>}
      {status === "ready" && latestSync && (
        <div className="status-banner">
          Latest sync: {latestSync.status}
          {latestSync.finishedAtIso ? ` at ${latestSync.finishedAtIso}` : ""}
          {latestSync.message ? ` - ${latestSync.message}` : ""}
        </div>
      )}
      {status === "error" && (
        <div className="status-banner error">{error}. Showing cached data when available.</div>
      )}
      {activeSection === "wishlist" && <WishlistDealsView deals={wishlistDeals} isRefreshing={isRefreshing} onRefresh={refresh} />}
      {activeSection === "search" && <GameSearchView />}
      {activeSection === "library" && <LibraryView games={libraryGames} />}
      {activeSection === "unplayed" && <UnplayedView games={libraryGames} />}
      {activeSection === "achievements" && <AchievementsView games={libraryGames} />}
      {activeSection === "stats" && <StatsView games={libraryGames} />}
      {activeSection === "history" && <HistoryView syncRuns={syncRuns} />}
      {activeSection === "settings" && <SettingsView />}
    </AppShell>
  );
}
