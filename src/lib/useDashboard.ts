import { useCallback, useEffect, useState } from "react";
import { loadDashboard, refreshNow, type DashboardPayload } from "./api";

type DashboardStatus = "loading" | "ready" | "refreshing" | "error";

export function useDashboard() {
  const [dashboard, setDashboard] = useState<DashboardPayload | null>(null);
  const [status, setStatus] = useState<DashboardStatus>("loading");
  const [error, setError] = useState<string | null>(null);

  useEffect(() => {
    loadDashboard()
      .then((payload) => {
        setDashboard(payload);
        setStatus("ready");
      })
      .catch((caught: unknown) => {
        setError(caught instanceof Error ? caught.message : "Unable to load dashboard");
        setStatus("error");
      });
  }, []);

  const refresh = useCallback(async () => {
    setStatus("refreshing");
    try {
      const payload = await refreshNow();
      setDashboard(payload);
      setStatus("ready");
    } catch (caught) {
      setError(caught instanceof Error ? caught.message : "Unable to refresh");
      setStatus("error");
    }
  }, []);

  return { dashboard, status, error, refresh };
}
