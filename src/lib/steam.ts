import type { GameSummary } from "../types/domain";

const STEAM_CDN_BASE = "https://cdn.cloudflare.steamstatic.com/steam/apps";
const STEAM_STORE_BASE = "https://store.steampowered.com/app";

export function getSteamStoreUrl(appId: number): string {
  return `${STEAM_STORE_BASE}/${appId}/`;
}

export function getGameCoverUrl(game: GameSummary): string {
  const capsuleUrl = game.capsuleUrl?.trim();
  if (capsuleUrl && /^https?:\/\//i.test(capsuleUrl)) {
    return capsuleUrl;
  }
  return `${STEAM_CDN_BASE}/${game.appId}/header.jpg`;
}

export async function openSteamStorePage(appId: number, title: string): Promise<void> {
  const url = getSteamStoreUrl(appId);

  if ("__TAURI_INTERNALS__" in window) {
    try {
      const { WebviewWindow } = await import("@tauri-apps/api/webviewWindow");
      const label = `steam-${appId}`;
      const existingWindow = await WebviewWindow.getByLabel(label);

      if (existingWindow) {
        await existingWindow.setFocus();
        return;
      }

      const steamWindow = new WebviewWindow(label, {
        title: `${title} on Steam`,
        url,
        width: 1180,
        height: 760,
        minWidth: 900,
        minHeight: 620,
        resizable: true,
      });

      await new Promise<void>((resolve, reject) => {
        void steamWindow.once("tauri://created", () => resolve());
        void steamWindow.once("tauri://error", (event) => reject(event.payload));
      });
      return;
    } catch (error) {
      console.warn("Unable to open Steam in an app webview.", error);
    }
  }

  window.open(url, "_blank", "noopener,noreferrer");
}
