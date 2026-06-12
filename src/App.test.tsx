import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import App from "./App";

describe("App", () => {
  it("opens on Wishlist Deals", () => {
    render(<App />);
    expect(screen.getByRole("button", { name: "Wishlist Deals" })).toHaveAttribute("aria-current", "page");
    expect(screen.getByRole("heading", { name: "Wishlist Deals" })).toBeInTheDocument();
    expect(screen.getByText("Example Strategy Game")).toBeInTheDocument();
  });

  it("shows strict unplayed games", async () => {
    render(<App />);
    await userEvent.click(screen.getByRole("button", { name: "Unplayed" }));
    expect(screen.getByRole("button", { name: "Unplayed" })).toHaveAttribute("aria-current", "page");
    expect(screen.getByRole("heading", { name: "Unplayed" })).toBeInTheDocument();
    expect(screen.getByText("Example Strategy Game")).toBeInTheDocument();
    expect(screen.queryByText("Example Builder")).not.toBeInTheDocument();
  });

  it("shows seeded stats summary", async () => {
    render(<App />);
    await userEvent.click(screen.getByRole("button", { name: "Stats" }));
    expect(screen.getByRole("heading", { name: "Stats" })).toBeInTheDocument();
    expect(screen.getByText("Total games")).toBeInTheDocument();
    expect(screen.getByText("Played games")).toBeInTheDocument();
    expect(screen.getByText("Unplayed games")).toBeInTheDocument();
    expect(screen.getByRole("cell", { name: "2" })).toBeInTheDocument();
    expect(screen.getAllByRole("cell", { name: "1" })).toHaveLength(2);
  });

  it("marks table headers as column scopes", () => {
    render(<App />);
    expect(screen.getAllByRole("columnheader")[0]).toHaveAttribute("scope", "col");
  });

  it("shows setup controls while keeping refresh disabled", async () => {
    render(<App />);
    expect(screen.getByRole("button", { name: "Refresh prices" })).toBeDisabled();
    await userEvent.click(screen.getByRole("button", { name: "Settings" }));
    expect(screen.getByLabelText("SteamID64 or profile URL")).toBeInTheDocument();
    expect(screen.getByLabelText("Steam Web API key")).toBeInTheDocument();
    expect(screen.getByLabelText("IsThereAnyDeal API key")).toBeInTheDocument();
    expect(screen.getByRole("button", { name: "Save setup" })).toBeEnabled();
  });
});
