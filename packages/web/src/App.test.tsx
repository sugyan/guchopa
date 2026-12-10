import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { createEngineError, type Engine, type Puzzle } from "guchopa-player";
import { createFixtureEngine, fixtures } from "guchopa-player/testing";
import { describe, expect, it, vi } from "vitest";
import { App } from "./App.js";

/** An engine that hands out the given seeds, one after the other. */
function engineWithSeeds(...seeds: string[]): Engine {
  const upcoming = [...seeds];
  return createFixtureEngine({ randomSeed: () => upcoming.shift() ?? "0" });
}

function givens(puzzle: Puzzle): number {
  return puzzle.givens.flat().filter((hand) => hand !== null).length;
}

describe("App", () => {
  it("shows the first puzzle of the engine", async () => {
    render(<App engine={engineWithSeeds()} />);
    expect(screen.getByText("Preparing a puzzle…")).toBeInTheDocument();

    expect(await screen.findByRole("grid")).toBeInTheDocument();
    expect(screen.queryByText("Preparing a puzzle…")).toBeNull();
    expect(screen.getAllByRole("gridcell")).toHaveLength(36);
    expect(screen.getAllByRole("gridcell", { name: /, given/ })).toHaveLength(
      givens(fixtures.easy6.puzzle),
    );
    expect(screen.getByText("Difficulty: Easy")).toBeInTheDocument();
  });

  it("asks the engine for the same game with the first seed", async () => {
    const engine = engineWithSeeds();
    const generate = vi.spyOn(engine, "generate");
    render(<App engine={engine} />);
    await screen.findByRole("grid");
    expect(generate).toHaveBeenCalledWith({ rules: { hands: 2 }, size: 6, seed: "0" });
  });

  it("replaces the puzzle when a new one is asked for", async () => {
    const user = userEvent.setup();
    const engine = engineWithSeeds("1");
    const generate = vi.spyOn(engine, "generate");
    render(<App engine={engine} />);
    await screen.findByText("Difficulty: Easy");

    await user.click(screen.getByRole("button", { name: "New puzzle" }));
    expect(await screen.findByText("Difficulty: Medium")).toBeInTheDocument();
    expect(generate).toHaveBeenLastCalledWith({ rules: { hands: 2 }, size: 6, seed: "1" });
    expect(screen.getAllByRole("gridcell", { name: /, given/ })).toHaveLength(
      givens(fixtures.medium6.puzzle),
    );
  });

  it("starts the new puzzle without the entries of the old one", async () => {
    const user = userEvent.setup();
    // Both seeds lead to the same fixture.
    render(<App engine={engineWithSeeds("2")} />);
    await screen.findByRole("grid");
    await user.click(screen.getByRole("gridcell", { name: /^Row 1, column 3, empty/ }));
    expect(screen.getByRole("gridcell", { name: /^Row 1, column 3, rock/ })).toBeInTheDocument();

    await user.click(screen.getByRole("button", { name: "New puzzle" }));
    expect(
      await screen.findByRole("gridcell", { name: /^Row 1, column 3, empty/ }),
    ).toBeInTheDocument();
  });

  it("reports a failure of the engine and offers another puzzle", async () => {
    const user = userEvent.setup();
    // The engine hands out the seed that just failed: asking again must still work.
    const engine = engineWithSeeds("0");
    vi.spyOn(engine, "generate").mockRejectedValueOnce(
      createEngineError("target-not-reached", "no puzzle of that difficulty was found"),
    );
    render(<App engine={engine} />);

    const alert = await screen.findByRole("alert");
    expect(alert).toHaveTextContent("The puzzle could not be prepared (target-not-reached).");
    expect(screen.queryByRole("grid")).toBeNull();

    await user.click(screen.getByRole("button", { name: "Try another one" }));
    expect(await screen.findByRole("grid")).toBeInTheDocument();
    expect(screen.queryByRole("alert")).toBeNull();
  });
});
