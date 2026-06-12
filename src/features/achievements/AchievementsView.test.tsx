import { render, screen } from "@testing-library/react";
import { describe, expect, it } from "vitest";
import { AchievementsView } from "./AchievementsView";

describe("AchievementsView", () => {
  it("shows unsupported achievement state", () => {
    render(
      <AchievementsView
        games={[
          {
            appId: 1,
            title: "No Achievements",
            playtimeForeverMinutes: 10,
            achievementUnlocked: null,
            achievementTotal: null,
            lastSyncedIso: null,
          },
        ]}
      />,
    );
    expect(screen.getByText("No Achievements")).toBeInTheDocument();
    expect(screen.getByText("No achievement data")).toBeInTheDocument();
  });
});
