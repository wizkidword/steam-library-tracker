import { useState } from "react";
import { GameCard, type GameCardMetric } from "../../components/GameCard";
import { GameDetailPanel, type GameDetailMetric } from "../../components/GameDetailPanel";
import { ViewModeToggle, type CardViewMode } from "../../components/ViewModeToggle";
import { formatPlaytime } from "../../lib/format";
import { getGameCoverUrl } from "../../lib/steam";
import type { LibraryGame } from "../../types/domain";

interface LibraryViewProps {
  games: LibraryGame[];
}

export function LibraryView({ games }: LibraryViewProps) {
  const [viewMode, setViewMode] = useState<CardViewMode>("list");
  const [selectedAppId, setSelectedAppId] = useState<number | null>(null);
  const selectedGame = games.find((game) => game.appId === selectedAppId) ?? null;

  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Library</h1>
          <p>All owned games with playtime and completion context.</p>
        </div>
        <ViewModeToggle mode={viewMode} onModeChange={setViewMode} />
      </header>
      {games.length === 0 ? (
        <div className="empty-state">No library games synced yet.</div>
      ) : (
        <div className={selectedGame ? "game-browser" : "game-browser single"}>
          <div className={viewMode === "grid" ? "game-card-collection game-card-grid" : "game-card-collection game-card-list"} data-testid="library-card-collection">
            {games.map((game) => (
              <GameCard
                appId={game.appId}
                badges={game.playtimeForeverMinutes === 0 ? ["Unplayed"] : []}
                coverUrl={getGameCoverUrl(game)}
                key={game.appId}
                metrics={getLibraryCardMetrics(game)}
                mode={viewMode}
                onSelect={() => setSelectedAppId(game.appId)}
                selected={game.appId === selectedAppId}
                title={game.title}
              />
            ))}
          </div>
          {selectedGame && (
            <GameDetailPanel game={selectedGame} metrics={getLibraryDetailMetrics(selectedGame)} onClose={() => setSelectedAppId(null)} />
          )}
        </div>
      )}
    </div>
  );
}

function getLibraryCardMetrics(game: LibraryGame): GameCardMetric[] {
  return [
    { label: "Playtime", value: formatPlaytime(game.playtimeForeverMinutes), tone: game.playtimeForeverMinutes === 0 ? "warning" : undefined },
    { label: "Achievements", value: getAchievementText(game) },
  ];
}

function getLibraryDetailMetrics(game: LibraryGame): GameDetailMetric[] {
  return [
    { label: "Steam AppID", value: game.appId },
    { label: "Playtime", value: formatPlaytime(game.playtimeForeverMinutes) },
    { label: "Achievements", value: getAchievementText(game) },
    { label: "Last synced", value: game.lastSyncedIso ?? "-" },
  ];
}

function getAchievementText(game: LibraryGame): string {
  return game.achievementTotal === null ? "No data" : `${game.achievementUnlocked}/${game.achievementTotal}`;
}
