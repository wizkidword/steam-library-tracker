import { DataTable } from "../../components/DataTable";
import type { LibraryGame } from "../../types/domain";

interface AchievementsViewProps {
  games: LibraryGame[];
}

export function AchievementsView({ games }: AchievementsViewProps) {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Achievements</h1>
          <p>Completion summaries for games that expose achievement data.</p>
        </div>
      </header>
      <DataTable
        rows={games}
        rowKey={(game) => game.appId}
        columns={[
          { key: "game", header: "Game", render: (game) => <strong>{game.title}</strong> },
          {
            key: "completion",
            header: "Completion",
            render: (game) =>
              game.achievementTotal === null ? "No achievement data" : `${game.achievementUnlocked}/${game.achievementTotal}`,
          },
        ]}
      />
    </div>
  );
}
