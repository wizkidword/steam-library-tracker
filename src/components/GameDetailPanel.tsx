import type { MouseEvent, ReactNode } from "react";
import { ExternalLink, X } from "lucide-react";
import type { GameSummary } from "../types/domain";
import { getGameCoverUrl, getSteamStoreUrl, openSteamStorePage } from "../lib/steam";

export interface GameDetailMetric {
  label: string;
  value: ReactNode;
}

interface GameDetailPanelProps {
  game: GameSummary;
  metrics: GameDetailMetric[];
  children?: ReactNode;
  extraAction?: ReactNode;
  onClose: () => void;
}

export function GameDetailPanel({ children, extraAction, game, metrics, onClose }: GameDetailPanelProps) {
  const steamUrl = getSteamStoreUrl(game.appId);

  function handleSteamClick(event: MouseEvent<HTMLAnchorElement>) {
    if (event.defaultPrevented || event.button !== 0 || event.metaKey || event.altKey || event.ctrlKey || event.shiftKey) {
      return;
    }

    event.preventDefault();
    void openSteamStorePage(game.appId, game.title);
  }

  return (
    <aside aria-label={`${game.title} details`} className="game-detail-panel" data-layout="docked">
      <div className="game-detail-art">
        <img alt={`${game.title} cover`} src={getGameCoverUrl(game)} />
        <button aria-label="Close preview" className="icon-button detail-close" onClick={onClose} title="Close preview" type="button">
          <X size={17} />
        </button>
      </div>
      <div className="game-detail-content">
        <p className="panel-eyebrow">Selected game</p>
        <h2>Steam page preview</h2>
        <h3>{game.title}</h3>
        <dl className="game-detail-metrics">
          {metrics.map((metric) => (
            <div key={metric.label}>
              <dt>{metric.label}</dt>
              <dd>{metric.value}</dd>
            </div>
          ))}
        </dl>
        {children}
        <div className="game-detail-actions">
          <a className="primary-button steam-page-link" href={steamUrl} onClick={handleSteamClick} rel="noreferrer" target="_blank">
            <ExternalLink size={16} />
            <span>Open Steam page</span>
          </a>
          {extraAction}
        </div>
      </div>
    </aside>
  );
}
