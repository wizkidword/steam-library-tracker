export function SettingsView() {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Settings</h1>
          <p>Steam profile, API keys, alerts, notifications, and local data controls.</p>
        </div>
      </header>
      <section className="settings-grid">
        <label>
          Default alert threshold
          <input defaultValue="50" aria-label="Default alert threshold" />
        </label>
        <button className="primary-button" disabled type="button">
          Save settings
        </button>
      </section>
    </div>
  );
}
