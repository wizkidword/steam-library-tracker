import { render, screen, waitFor } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { beforeEach, describe, expect, it, vi } from "vitest";
import { loadSetupStatus, saveSetup } from "../../lib/api";
import { SetupView } from "./SetupView";

vi.mock("../../lib/api", () => ({
  loadSetupStatus: vi.fn(),
  saveSetup: vi.fn(),
}));

describe("SetupView", () => {
  beforeEach(() => {
    vi.mocked(loadSetupStatus).mockResolvedValue({
      steamId: "76561198000000000",
      defaultDiscountThreshold: 65,
      hasSteamApiKey: true,
      hasItadApiKey: true,
    });
    vi.mocked(saveSetup).mockResolvedValue(undefined);
  });

  it("loads saved setup status into the settings form", async () => {
    render(<SetupView />);

    await waitFor(() => {
      expect(screen.getByLabelText("SteamID64 or profile URL")).toHaveValue("76561198000000000");
    });
    expect(screen.getByLabelText("Default alert threshold")).toHaveValue(65);
    expect(screen.getByLabelText("Steam Web API key")).not.toBeRequired();
    expect(screen.getByLabelText("IsThereAnyDeal API key")).not.toBeRequired();
    expect(screen.getByText("Steam Web API key saved")).toBeInTheDocument();
    expect(screen.getByText("IsThereAnyDeal API key saved")).toBeInTheDocument();
  });

  it("can re-save settings without re-entering already stored API keys", async () => {
    render(<SetupView />);

    await waitFor(() => {
      expect(screen.getByLabelText("SteamID64 or profile URL")).toHaveValue("76561198000000000");
    });
    await userEvent.click(screen.getByRole("button", { name: "Save setup" }));

    expect(saveSetup).toHaveBeenCalledWith({
      steamId: "76561198000000000",
      steamApiKey: "",
      itadApiKey: "",
      defaultDiscountThreshold: 65,
    });
  });
});
