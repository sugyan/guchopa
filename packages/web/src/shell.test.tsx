import { render } from "@testing-library/react";
import { defaultMessages } from "guchopa-player";
import { createFixtureEngine } from "guchopa-player/testing";
import { describe, expect, it } from "vitest";
import page from "../index.html?raw";
import { App } from "./App.js";

/** The elements of a header with their classes and their text. */
function parts(header: Element | null): string[][] {
  if (header === null) throw new Error("there is no header");
  return [...header.children].map((element) => [
    element.tagName,
    element.className,
    element.textContent.trim(),
  ]);
}

// `index.html` holds what the visitor sees until the script has run. It is
// written by hand, so these tests hold it to what the app shows next.
describe("the page before its script has run", () => {
  const shell = new DOMParser().parseFromString(page, "text/html");

  it("shows the header of the app, which takes its place", () => {
    const { container } = render(<App engine={createFixtureEngine()} />);
    const shown = shell.querySelector("#root > .app > .app-header");
    expect(parts(shown)).toEqual(parts(container.querySelector(".app > .app-header")));
    expect(parts(shown)).toHaveLength(2);
  });

  it("waits with the word of the app that waits for its engine", () => {
    render(<App engine={createFixtureEngine()} />);
    const line = shell.querySelector("#root > .app > .app-main > .app-wait");
    expect(line?.textContent).toBe(defaultMessages.app.loading);
  });

  it("tells a browser without scripts what the page needs, in place of the line that waits", () => {
    const [inHead, inBody] = [
      shell.querySelector("head noscript"),
      shell.querySelector("#root .app-main noscript"),
    ].map((element) => element?.innerHTML ?? "");
    expect(inHead?.replace(/\s+/g, "")).toBe("<style>.app-wait{display:none;}</style>");
    expect(inBody).toContain("This page needs JavaScript");
  });

  it("has the title of the app without a puzzle", () => {
    expect(shell.title).toBe("guchopa");
  });
});
