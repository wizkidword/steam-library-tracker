import { Grid2X2, List } from "lucide-react";

export type CardViewMode = "list" | "grid";

interface ViewModeToggleProps {
  mode: CardViewMode;
  onModeChange: (mode: CardViewMode) => void;
}

export function ViewModeToggle({ mode, onModeChange }: ViewModeToggleProps) {
  return (
    <div aria-label="Card view mode" className="view-toggle" role="group">
      <button
        aria-label="List view"
        aria-pressed={mode === "list"}
        className={mode === "list" ? "view-toggle-button active" : "view-toggle-button"}
        onClick={() => onModeChange("list")}
        title="List view"
        type="button"
      >
        <List size={16} />
        <span>List</span>
      </button>
      <button
        aria-label="Grid view"
        aria-pressed={mode === "grid"}
        className={mode === "grid" ? "view-toggle-button active" : "view-toggle-button"}
        onClick={() => onModeChange("grid")}
        title="Grid view"
        type="button"
      >
        <Grid2X2 size={16} />
        <span>Grid</span>
      </button>
    </div>
  );
}
