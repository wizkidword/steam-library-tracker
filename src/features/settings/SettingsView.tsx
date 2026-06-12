import { SetupView } from "../setup/SetupView";
import { sendTestNotification } from "../../lib/api";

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
      <section className="settings-panel compact-settings">
        <div>
          <h2>Notifications</h2>
          <p>Send a local Windows notification to confirm app alerts are enabled.</p>
        </div>
        <button className="primary-button" onClick={() => void sendTestNotification()} type="button">
          Test notification
        </button>
      </section>
    </div>
  );
}
