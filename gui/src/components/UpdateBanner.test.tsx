import { emit } from "@tauri-apps/api/event";
import { act, render, screen } from "@testing-library/react";
import { describe, expect, test } from "vitest";
import type { UpdateProgress } from "../backend/types";
import { fakeBackend, running } from "../test/backend";
import { UpdateBanner } from "./UpdateBanner";

async function send(event: UpdateProgress) {
  await act(() => emit("update-progress", event));
}

describe("UpdateBanner", () => {
  test("follows checking, sized download, installing, and idle events", async () => {
    fakeBackend(running());
    render(<UpdateBanner />);
    await act(() => new Promise((resolve) => setTimeout(resolve)));

    expect(screen.queryByRole("progressbar")).toBeNull();

    await send({ kind: "checking" });
    expect(screen.getByText("Checking for updates…")).toBeInTheDocument();
    const checkingBar = screen.getByRole("progressbar", {
      name: "Checking for updates…",
    });
    expect(checkingBar).not.toHaveAttribute("aria-valuenow");

    await send({
      kind: "downloading",
      version: "1.0.7",
      downloaded: 4_500_000,
      total: 18_000_000,
    });
    expect(screen.getByText("Downloading 1.0.7…")).toBeInTheDocument();
    expect(screen.getByText("25%")).toBeInTheDocument();
    expect(screen.getByText("4.5 MB of 18 MB")).toBeInTheDocument();
    expect(
      screen.getByRole("progressbar", { name: "Downloading 1.0.7…" }),
    ).toHaveAttribute("aria-valuenow", "25");

    await send({ kind: "installing", version: "1.0.7" });
    expect(screen.getByText("Installing 1.0.7…")).toBeInTheDocument();
    expect(
      screen.getByText("The server will restart when ready."),
    ).toBeInTheDocument();
    expect(
      screen.getByRole("progressbar", { name: "Installing 1.0.7…" }),
    ).toHaveAttribute("aria-valuenow", "100");

    await send({ kind: "idle" });
    expect(screen.queryByRole("progressbar")).toBeNull();
  });

  test("stays indeterminate when download size is unknown", async () => {
    fakeBackend(running());
    render(<UpdateBanner />);
    await act(() => new Promise((resolve) => setTimeout(resolve)));

    await send({
      kind: "downloading",
      version: "1.0.7",
      downloaded: 3_000_000,
      total: null,
    });
    expect(screen.getByText("Downloading 1.0.7…")).toBeInTheDocument();
    expect(screen.queryByText(/%$/)).toBeNull();
    expect(screen.getByText("3 MB")).toBeInTheDocument();
    expect(
      screen.getByRole("progressbar", { name: "Downloading 1.0.7…" }),
    ).not.toHaveAttribute("aria-valuenow");
  });
});
