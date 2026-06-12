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
            render: (game) => {
              if (game.achievementTotal === null) return "No achievement data";
              const unlocked = game.achievementUnlocked ?? 0;
              const percent = game.achievementTotal === 0 ? 0 : Math.round((unlocked / game.achievementTotal) * 100);
              return `${unlocked}/${game.achievementTotal} (${percent}%)`;
            },
          },
        ]}
      />
    </div>
  );
}
