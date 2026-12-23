import { afterEach, describe, expect, it, vi } from "vitest";
import { focusInView, show, viewOf } from "./view.js";

/** Adds an element with a style to another one. */
function box(parent: Element, style: string): HTMLElement {
  const element = document.createElement("div");
  element.style.cssText = style;
  parent.append(element);
  return element;
}

/** Nothing is laid out here: how much an element shows of how much content is given by hand. */
function measures(element: Element, clientHeight: number, scrollHeight: number) {
  Object.defineProperties(element, {
    clientHeight: { configurable: true, value: clientHeight },
    scrollHeight: { configurable: true, value: scrollHeight },
  });
}

const { documentElement: page, body } = document;
const { innerHeight } = window;

afterEach(() => {
  vi.restoreAllMocks();
  Reflect.deleteProperty(document, "scrollingElement");
  window.innerHeight = innerHeight;
  body.replaceChildren();
  for (const element of [page, body]) {
    element.removeAttribute("style");
    Reflect.deleteProperty(element, "clientHeight");
    Reflect.deleteProperty(element, "scrollHeight");
  }
});

describe("the view of an element", () => {
  it("is the window where nothing around it scrolls", () => {
    window.innerHeight = 740;
    const inner = box(box(body, ""), "");
    expect(viewOf(inner)).toEqual({ scroller: page, shown: 740, free: 740 });
  });

  it("is that of the nearest box with more content than it shows", () => {
    window.innerHeight = 740;
    const outer = box(body, "overflow-y: auto");
    measures(outer, 684, 1200);
    const scroll = box(outer, "overflow-y: scroll");
    measures(scroll, 500, 900);
    const nearest = { scroller: scroll, shown: 500, free: 500 };
    expect(viewOf(box(scroll, ""))).toEqual(nearest);

    // One that has grown with its content, one that cannot scroll, one that only scrolls sideways.
    measures(scroll, 900, 900);
    const clipped = box(scroll, "overflow-y: hidden");
    measures(clipped, 100, 900);
    const wide = box(clipped, "overflow-x: auto; overflow-y: auto");
    measures(wide, 900, 900);
    const around = { scroller: outer, shown: 684, free: 684 };
    expect(viewOf(box(wide, ""))).toEqual(around);
  });

  it("is no higher than the window", () => {
    window.innerHeight = 740;
    const outer = box(body, "overflow-y: auto");
    measures(outer, 1000, 1200);
    const cut = { scroller: outer, shown: 1000, free: 740 };
    expect(viewOf(box(outer, ""))).toEqual(cut);
  });

  it("is that of the body only on a page that has an overflow of its own", () => {
    window.innerHeight = 740;
    const inner = box(body, "");
    page.style.overflow = "visible";
    body.style.overflowY = "auto";
    measures(body, 740, 1200);
    expect(viewOf(inner).scroller).toBe(page);
    page.style.overflow = "hidden";
    expect(viewOf(inner).scroller).toBe(body);
  });

  it("leaves out what the host says is covered", () => {
    window.innerHeight = 740;
    const outer = box(body, "overflow-y: auto; scroll-padding: 56px 0 10%");
    const { style } = outer;
    const original = window.getComputedStyle.bind(window);
    // The tests have no browser that takes the short form apart.
    vi.spyOn(window, "getComputedStyle").mockImplementation((element) =>
      element === outer
        ? ({
            overflowY: style.overflowY,
            scrollPaddingTop: "56px",
            scrollPaddingBottom: "10%",
          } as CSSStyleDeclaration)
        : original(element),
    );
    measures(outer, 600, 1200);
    const free = 600 - 56 - 60;
    expect(viewOf(box(outer, ""))).toEqual({ scroller: outer, shown: 600, free });
  });

  it("is that of the body on a page without a doctype, with the padding of the page", () => {
    window.innerHeight = 740;
    // What the browser says stands for the window there.
    Object.defineProperty(document, "scrollingElement", { configurable: true, value: body });
    page.style.setProperty("scroll-padding-top", "56px");
    expect(viewOf(box(body, ""))).toEqual({ scroller: body, shown: 740, free: 684 });
    // None stands for it where that body scrolls by itself, and in a browser that does not know.
    Object.defineProperty(document, "scrollingElement", { configurable: true, value: null });
    expect(viewOf(box(body, "")).scroller).toBe(page);
  });
});

describe("showing an element", () => {
  it("scrolls at once and as little as it takes, also to what gets the focus", () => {
    const scroll = vi
      .spyOn(Element.prototype, "scrollIntoView")
      .mockImplementation(() => undefined);
    const button = document.createElement("button");
    body.append(button);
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
