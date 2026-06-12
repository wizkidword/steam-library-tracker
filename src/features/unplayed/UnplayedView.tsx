import { DataTable } from "../../components/DataTable";
import { getUnplayedGames } from "../../lib/selectors";
import type { LibraryGame } from "../../types/domain";

interface UnplayedViewProps {
  games: LibraryGame[];
}

export function UnplayedView({ games }: UnplayedViewProps) {
  const unplayedGames = getUnplayedGames(games);
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Unplayed</h1>
          <p>Owned games with exactly zero minutes played.</p>
        </div>
      </header>
      <DataTable
        rows={unplayedGames}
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
