import { afterEach, describe, expect, it, vi } from "vitest";
import { focusInView, show } from "./view.js";

afterEach(() => {
  vi.restoreAllMocks();
  document.body.replaceChildren();
});

describe("showing an element", () => {
  it("scrolls at once and as little as it takes, also to what gets the focus", () => {
    const scroll = vi
      .spyOn(Element.prototype, "scrollIntoView")
      .mockImplementation(() => undefined);
    const button = document.createElement("button");
    document.body.append(button);
    const focus = vi.spyOn(button, "focus");
    const options = { block: "nearest", inline: "nearest", behavior: "instant" };
    show(button);
    expect(scroll.mock.calls).toEqual([[options]]);
    expect(focus).not.toHaveBeenCalled();
    // The browser would scroll to what has the focus as the page asks for, which can take a while.
    focusInView(button);
    expect(button).toHaveFocus();
    expect(focus).toHaveBeenCalledWith({ preventScroll: true });
    expect(scroll.mock.calls).toEqual([[options], [options]]);
    show(null);
    focusInView(null);
    expect(scroll).toHaveBeenCalledTimes(2);
  });
});
