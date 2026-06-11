import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it } from "vitest";
import App from "./App";

describe("App", () => {
  it("opens on Wishlist Deals", () => {
    render(<App />);
    expect(screen.getByRole("heading", { name: "Wishlist Deals" })).toBeInTheDocument();
    expect(screen.getByText("Example Strategy Game")).toBeInTheDocument();
  });

  it("shows strict unplayed games", async () => {
    render(<App />);
    await userEvent.click(screen.getByRole("button", { name: "Unplayed" }));
    expect(screen.getByRole("heading", { name: "Unplayed" })).toBeInTheDocument();
    expect(screen.getByText("Example Strategy Game")).toBeInTheDocument();
    expect(screen.queryByText("Example Builder")).not.toBeInTheDocument();
  });
});
