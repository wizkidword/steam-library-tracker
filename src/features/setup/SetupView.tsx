import { useState } from "react";
import { saveSetup } from "../../lib/api";

export function SetupView() {
  const [steamId, setSteamId] = useState("");
  const [steamApiKey, setSteamApiKey] = useState("");
  const [itadApiKey, setItadApiKey] = useState("");
  const [defaultDiscountThreshold, setDefaultDiscountThreshold] = useState(50);
  const [status, setStatus] = useState<"idle" | "saving" | "saved" | "error">("idle");

  async function handleSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setStatus("saving");
    try {
      await saveSetup({ steamId, steamApiKey, itadApiKey, defaultDiscountThreshold });
      setStatus("saved");
    } catch {
      setStatus("error");
    }
  }

  return (
    <form className="setup-form" onSubmit={handleSubmit}>
      <p className="setup-guidance">
        SteamID and alert defaults stay in the local database. API keys are stored in Windows Credential Manager.
      </p>
      <label>
        SteamID64 or profile URL
        <input
          aria-label="SteamID64 or profile URL"
          onChange={(event) => setSteamId(event.target.value)}
          required
          value={steamId}
        />
      </label>
      <label>
        Steam Web API key
        <input
          aria-label="Steam Web API key"
          onChange={(event) => setSteamApiKey(event.target.value)}
          required
          type="password"
          value={steamApiKey}
        />
      </label>
      <label>
        IsThereAnyDeal API key
        <input
          aria-label="IsThereAnyDeal API key"
          onChange={(event) => setItadApiKey(event.target.value)}
          required
          type="password"
          value={itadApiKey}
        />
      </label>
      <label>
        Default alert threshold
        <input
          aria-label="Default alert threshold"
          max="95"
          min="1"
          onChange={(event) => setDefaultDiscountThreshold(Number(event.target.value))}
          type="number"
          value={defaultDiscountThreshold}
        />
      </label>
      <label className="checkbox-row">
        <input aria-label="Allow Windows notifications" defaultChecked type="checkbox" />
        Allow Windows notifications
      </label>
      <button className="primary-button" disabled={status === "saving"} type="submit">
        {status === "saving" ? "Saving..." : "Save setup"}
      </button>
      {status === "saved" && <p className="form-note">Setup saved locally.</p>}
      {status === "error" && <p className="form-error">Setup could not be saved.</p>}
    </form>
  );
}
