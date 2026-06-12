import { DataTable } from "../../components/DataTable";
import { getLibrarySummary } from "../../lib/selectors";
import type { LibraryGame } from "../../types/domain";

interface StatsViewProps {
  games: LibraryGame[];
}

export function StatsView({ games }: StatsViewProps) {
  const summary = getLibrarySummary(games);
  const rows = [
    { statName: "total_games", label: "Total games", value: summary.totalGames },
    { statName: "played_games", label: "Played games", value: summary.playedGames },
    { statName: "unplayed_games", label: "Unplayed games", value: summary.unplayedGames },
  ];

  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Stats</h1>
          <p>Library snapshot totals before live Steam stats are wired.</p>
        </div>
      </header>
      <DataTable
        rows={rows}
        rowKey={(row) => row.statName}
        columns={[
          { key: "stat", header: "Stat", render: (row) => <strong>{row.label}</strong> },
          { key: "key", header: "Key", render: (row) => row.statName },
          { key: "value", header: "Value", render: (row) => row.value },
        ]}
      />
    </div>
  );
}
