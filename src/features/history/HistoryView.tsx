import { DataTable } from "../../components/DataTable";
import type { SyncRun } from "../../types/domain";

interface HistoryViewProps {
  syncRuns: SyncRun[];
}

export function HistoryView({ syncRuns }: HistoryViewProps) {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>History</h1>
          <p>Local refresh, price, playtime, and alert snapshots.</p>
        </div>
      </header>
      <DataTable
        rows={syncRuns}
        rowKey={(run) => run.id}
        columns={[
          { key: "started", header: "Started", render: (run) => run.startedAtIso },
          { key: "status", header: "Status", render: (run) => run.status },
          { key: "message", header: "Message", render: (run) => run.message },
        ]}
      />
      <section className="history-group">
        <h2>Alerts</h2>
        <p>No alert events captured yet.</p>
      </section>
      <section className="history-group">
        <h2>Price History</h2>
        <p>No price snapshots captured yet.</p>
      </section>
      <section className="history-group">
        <h2>Playtime Changes</h2>
        <p>No playtime changes captured yet.</p>
      </section>
      <section className="history-group">
        <h2>Achievement Changes</h2>
        <p>No achievement changes captured yet.</p>
      </section>
    </div>
  );
}
