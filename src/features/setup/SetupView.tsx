import { useEffect, useState } from "react";
import { loadSetupStatus, saveSetup } from "../../lib/api";

export function SetupView() {
  const [steamId, setSteamId] = useState("");
  const [steamApiKey, setSteamApiKey] = useState("");
  const [itadApiKey, setItadApiKey] = useState("");
  const [defaultDiscountThreshold, setDefaultDiscountThreshold] = useState(50);
  const [hasSteamApiKey, setHasSteamApiKey] = useState(false);
  const [hasItadApiKey, setHasItadApiKey] = useState(false);
  const [loadStatus, setLoadStatus] = useState<"loading" | "ready" | "error">("loading");
  const [status, setStatus] = useState<"idle" | "saving" | "saved" | "error">("idle");

  useEffect(() => {
    let isMounted = true;

    loadSetupStatus()
      .then((setup) => {
        if (!isMounted) {
          return;
        }
        setSteamId(setup.steamId);
        setDefaultDiscountThreshold(setup.defaultDiscountThreshold);
        setHasSteamApiKey(setup.hasSteamApiKey);
        setHasItadApiKey(setup.hasItadApiKey);
        setLoadStatus("ready");
      })
      .catch(() => {
        if (isMounted) {
          setLoadStatus("error");
        }
      });

    return () => {
      isMounted = false;
    };
  }, []);

  async function handleSubmit(event: React.FormEvent<HTMLFormElement>) {
    event.preventDefault();
    setStatus("saving");
    try {
      await saveSetup({ steamId, steamApiKey, itadApiKey, defaultDiscountThreshold });
      setHasSteamApiKey(hasSteamApiKey || steamApiKey.trim().length > 0);
      setHasItadApiKey(hasItadApiKey || itadApiKey.trim().length > 0);
      setSteamApiKey("");
      setItadApiKey("");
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
      {loadStatus === "loading" && <p className="form-note">Loading saved setup...</p>}
      {loadStatus === "error" && <p className="form-error">Saved setup could not be loaded.</p>}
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
        {hasSteamApiKey && <span className="saved-secret">Steam Web API key saved</span>}
        <input
          aria-label="Steam Web API key"
          onChange={(event) => setSteamApiKey(event.target.value)}
          placeholder={hasSteamApiKey ? "Saved - leave blank to keep current key" : undefined}
          required={!hasSteamApiKey}
          type="password"
          value={steamApiKey}
        />
      </label>
      <label>
        IsThereAnyDeal API key
        {hasItadApiKey && <span className="saved-secret">IsThereAnyDeal API key saved</span>}
        <input
          aria-label="IsThereAnyDeal API key"
          onChange={(event) => setItadApiKey(event.target.value)}
          placeholder={hasItadApiKey ? "Saved - leave blank to keep current key" : undefined}
          required={!hasItadApiKey}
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
