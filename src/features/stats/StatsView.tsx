export function StatsView() {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Stats</h1>
          <p>Steam per-game stats appear here when a game exposes them.</p>
        </div>
      </header>
      <section className="empty-state">No stat snapshots synced yet.</section>
    </div>
  );
}
