import { DataTable } from "../../components/DataTable";
import { formatPlaytime } from "../../lib/format";
import type { LibraryGame } from "../../types/domain";

interface LibraryViewProps {
  games: LibraryGame[];
}

export function LibraryView({ games }: LibraryViewProps) {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Library</h1>
          <p>All owned games with playtime and completion context.</p>
        </div>
      </header>
      <DataTable
        rows={games}
        rowKey={(game) => game.appId}
        columns={[
          { key: "game", header: "Game", render: (game) => <strong>{game.title}</strong> },
          { key: "playtime", header: "Playtime", render: (game) => formatPlaytime(game.playtimeForeverMinutes) },
          {
            key: "achievements",
            header: "Achievements",
            render: (game) => (game.achievementTotal === null ? "No data" : `${game.achievementUnlocked}/${game.achievementTotal}`),
          },
          { key: "synced", header: "Last synced", render: (game) => game.lastSyncedIso ?? "-" },
        ]}
      />
    </div>
  );
}
