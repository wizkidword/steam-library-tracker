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
