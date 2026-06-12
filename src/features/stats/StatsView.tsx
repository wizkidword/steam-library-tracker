import { DataTable } from "../../components/DataTable";
import { getLibrarySummary } from "../../lib/selectors";
import type { LibraryGame } from "../../types/domain";

interface StatsViewProps {
  games: LibraryGame[];
}

export function StatsView({ games }: StatsViewProps) {
  const summary = getLibrarySummary(games);
  const rows = [
    { metric: "Total games", value: summary.totalGames },
    { metric: "Played games", value: summary.playedGames },
    { metric: "Unplayed games", value: summary.unplayedGames },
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
        rowKey={(row) => row.metric}
        columns={[
          { key: "metric", header: "Metric", render: (row) => <strong>{row.metric}</strong> },
          { key: "value", header: "Value", render: (row) => row.value },
        ]}
      />
    </div>
  );
}
