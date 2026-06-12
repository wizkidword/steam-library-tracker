import clsx from "clsx";
import type { CardViewMode } from "./ViewModeToggle";

export interface GameCardMetric {
  label: string;
  value: string;
  tone?: "good" | "warning" | "muted";
}

interface GameCardProps {
  appId: number;
  title: string;
  coverUrl: string;
  mode: CardViewMode;
  selected: boolean;
  metrics: GameCardMetric[];
  badges?: string[];
  onSelect: () => void;
}

export function GameCard({ appId, badges = [], coverUrl, metrics, mode, onSelect, selected, title }: GameCardProps) {
  return (
    <button
      aria-label={title}
      aria-pressed={selected}
      className={clsx("game-card", mode === "grid" ? "game-card-grid-item" : "game-card-list-item", selected && "selected")}
      onClick={onSelect}
      type="button"
    >
      <img alt={`${title} cover`} className="game-card-cover" loading="lazy" src={coverUrl} />
      <span className="game-card-body">
        <span className="game-card-title-row">
          <strong className="game-card-title">{title}</strong>
          <span className="game-card-appid">#{appId}</span>
        </span>
        {badges.length > 0 && (
          <span className="game-card-badges">
            {badges.map((badge) => (
              <span className="game-card-badge" key={badge}>
                {badge}
              </span>
            ))}
          </span>
        )}
        <span className="game-card-metrics">
          {metrics.map((metric) => (
            <span className={clsx("game-card-metric", metric.tone && `tone-${metric.tone}`)} key={metric.label}>
              <span>{metric.label}</span>
              <strong>{metric.value}</strong>
            </span>
          ))}
        </span>
      </span>
    </button>
  );
}
