import { render, screen } from "@testing-library/react";
import userEvent from "@testing-library/user-event";
import { describe, expect, it, vi } from "vitest";
import { defaultMessages } from "../messages.js";
import { CompletionBanner } from "./CompletionBanner.js";

describe("CompletionBanner", () => {
  it("congratulates and sums up the help that was used", () => {
    render(<CompletionBanner messages={defaultMessages} assists={{ checks: 2, hints: 0 }} />);
    expect(screen.getByText("Solved!")).toBeInTheDocument();
    expect(screen.getByText("With 2 checks.")).toBeInTheDocument();
    expect(screen.queryByRole("button")).toBeNull();
  });

  it("says nothing about help where none was offered", () => {
    const { container } = render(<CompletionBanner messages={defaultMessages} />);
    expect(container).toHaveTextContent(/^Solved!$/);
  });

  it("offers another puzzle when the host provides one", async () => {
    const user = userEvent.setup();
    const onNewPuzzle = vi.fn<() => void>();
    render(
      <CompletionBanner
        messages={defaultMessages}
        assists={{ checks: 0, hints: 0 }}
        onNewPuzzle={onNewPuzzle}
      />,
    );
    expect(screen.getByText("Without any checks or hints.")).toBeInTheDocument();
    await user.click(screen.getByRole("button", { name: "New puzzle" }));
    expect(onNewPuzzle).toHaveBeenCalledTimes(1);
  });
});
