import { SetupView } from "../setup/SetupView";

export function SettingsView() {
  return (
    <div className="view-stack">
      <header className="view-header">
        <div>
          <h1>Settings</h1>
          <p>Steam profile, API keys, alerts, notifications, and local data controls.</p>
        </div>
      </header>
      <section className="settings-panel">
        <SetupView />
      </section>
    </div>
  );
}
