import type { ReactNode } from "react";
import { BarChart3, Bell, Gamepad2, History, ListChecks, Search, Settings, Star, Trophy } from "lucide-react";

export type AppSection = "wishlist" | "search" | "library" | "unplayed" | "achievements" | "stats" | "history" | "settings";

const navItems: Array<{ id: AppSection; label: string; icon: ReactNode }> = [
  { id: "wishlist", label: "Wishlist Deals", icon: <Star size={17} /> },
  { id: "search", label: "Game Search", icon: <Search size={17} /> },
  { id: "library", label: "Library", icon: <Gamepad2 size={17} /> },
  { id: "unplayed", label: "Unplayed", icon: <ListChecks size={17} /> },
  { id: "achievements", label: "Achievements", icon: <Trophy size={17} /> },
  { id: "stats", label: "Stats", icon: <BarChart3 size={17} /> },
  { id: "history", label: "History", icon: <History size={17} /> },
  { id: "settings", label: "Settings", icon: <Settings size={17} /> },
];

interface AppShellProps {
  activeSection: AppSection;
  onSectionChange: (section: AppSection) => void;
  children: ReactNode;
}

export function AppShell({ activeSection, onSectionChange, children }: AppShellProps) {
  return (
    <div className="app-shell">
      <aside className="sidebar">
        <div className="brand">
          <Bell size={18} />
          <span>Steam WL</span>
        </div>
        <nav className="nav-list" aria-label="Primary">
          {navItems.map((item) => (
            <button
              aria-current={item.id === activeSection ? "page" : undefined}
              className={item.id === activeSection ? "nav-item active" : "nav-item"}
              key={item.id}
              onClick={() => onSectionChange(item.id)}
              type="button"
            >
              {item.icon}
              <span>{item.label}</span>
            </button>
          ))}
        </nav>
      </aside>
      <section className="workspace">{children}</section>
    </div>
  );
}
