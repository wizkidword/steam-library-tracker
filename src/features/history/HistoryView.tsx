import { DataTable } from "../../components/DataTable";
import { seedSyncRuns } from "../../data/seed";

export function HistoryView() {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>History</h1>
          <p>Local refresh, price, playtime, and alert snapshots.</p>
        </div>
      </header>
      <DataTable
        rows={seedSyncRuns}
        rowKey={(run) => run.id}
        columns={[
          { key: "started", header: "Started", render: (run) => run.startedAtIso },
          { key: "status", header: "Status", render: (run) => run.status },
          { key: "message", header: "Message", render: (run) => run.message },
        ]}
      />
    </div>
  );
}
