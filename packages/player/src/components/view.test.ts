import { afterEach, describe, expect, it, vi } from "vitest";
import { focusInView, inReach, reach, show, viewOf } from "./view.js";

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

/** The tests have no browser that says what a box with a fixed place is placed in, if anything. */
function placedIn(element: Element, parent: Element | null) {
  Object.defineProperty(element, "offsetParent", { configurable: true, value: parent });
}

describe("the view of an element", () => {
  it("is the window where nothing around it scrolls", () => {
    window.innerHeight = 740;
    const inner = box(box(body, ""), "");
    expect(viewOf(inner)).toEqual({ scroller: page, shown: 740, height: 740, free: 740 });
  });

  it("is that of the nearest box with more content than it shows", () => {
    window.innerHeight = 740;
    const outer = box(body, "overflow-y: auto");
    measures(outer, 684, 1200);
    const scroll = box(outer, "overflow-y: scroll");
    measures(scroll, 500, 900);
    const nearest = { scroller: scroll, shown: 500, height: 500, free: 500 };
    expect(viewOf(box(scroll, ""))).toEqual(nearest);

    // One that has grown with its content, one that cannot scroll, one that only scrolls sideways.
    measures(scroll, 900, 900);
    const clipped = box(scroll, "overflow-y: hidden");
    measures(clipped, 100, 900);
    const wide = box(clipped, "overflow-x: auto; overflow-y: auto");
    measures(wide, 900, 900);
    const around = { scroller: outer, shown: 684, height: 684, free: 684 };
    expect(viewOf(box(wide, ""))).toEqual(around);
  });

  it("is no higher than the window", () => {
    window.innerHeight = 740;
    const outer = box(body, "overflow-y: auto");
    measures(outer, 1000, 1200);
    const cut = { scroller: outer, shown: 1000, height: 740, free: 740 };
    expect(viewOf(box(outer, ""))).toEqual(cut);
  });

  it("is that of a box beyond the shadow tree in which the element stands", () => {
    window.innerHeight = 740;
    const outer = box(body, "overflow-y: auto");
    measures(outer, 684, 1200);
    const host = box(outer, "");
    const root = host.attachShadow({ mode: "open" });
    const inner = document.createElement("div");
    root.append(inner);
    expect(viewOf(inner).scroller).toBe(outer);
    // The box can also be in there, around the slot for what the host has as its content.
    const around = document.createElement("div");
    around.style.overflowY = "auto";
    measures(around, 400, 1200);
    const slot = document.createElement("slot");
    around.append(slot);
    root.append(around);
    const content = box(host, "");
    Object.defineProperty(content, "assignedSlot", { value: slot });
    expect(viewOf(content).scroller).toBe(around);
  });

  it("is the window around a box with a fixed place, unless that box scrolls itself", () => {
    window.innerHeight = 740;
    const outer = box(body, "overflow-y: auto");
    measures(outer, 684, 1200);
    const dialog = box(outer, "position: fixed; overflow-y: auto");
    measures(dialog, 900, 900);
    const inner = box(box(dialog, ""), "");
    // Some browsers name the body here and not nothing.
    for (const parent of [null, body]) {
      placedIn(dialog, parent);
      expect(viewOf(inner).scroller).toBe(page);
    }
    // It has its place in a box that has a `transform`, for example, and scrolls with it.
    placedIn(dialog, outer);
    expect(viewOf(inner).scroller).toBe(outer);
    measures(dialog, 700, 900);
    expect(viewOf(inner).scroller).toBe(dialog);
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
    expect(viewOf(box(outer, ""))).toEqual({ scroller: outer, shown: 600, height: 600, free });
  });

  it("does not take half of the view for a bar", () => {
    window.innerHeight = 740;
    page.style.setProperty("scroll-padding-top", "40%");
    expect(viewOf(box(body, ""))).toMatchObject({ height: 740, free: 444 });
    page.style.setProperty("scroll-padding-top", "50%");
    expect(viewOf(box(body, ""))).toMatchObject({ height: 740, free: 740 });
  });

  it("is that of the body on a page without a doctype, with the padding of the page", () => {
    window.innerHeight = 740;
    // What the browser says stands for the window there.
    Object.defineProperty(document, "scrollingElement", { configurable: true, value: body });
    page.style.setProperty("scroll-padding-top", "56px");
    const view = viewOf(box(body, ""));
    expect(view.scroller).toBe(body);
    expect(view).toMatchObject({ shown: 740, free: 684 });
    // None stands for it where that body scrolls by itself, and in a browser that does not know.
    Object.defineProperty(document, "scrollingElement", { configurable: true, value: null });
    expect(viewOf(box(body, "")).scroller).toBe(page);
  });
});

describe("the reach of an element", () => {
  /** An element that begins 300 pixels down the window, in a box that shows 500 pixels from its top. */
  function inBox(style: string): { element: HTMLElement; around: HTMLElement } {
    const around = box(body, style);
    measures(around, 500, 900);
    placedIn(around, null);
    vi.spyOn(around, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 0, 328, 500));
    const element = box(around, "");
    vi.spyOn(element, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 300, 328, 160));
    return { element, around };
  }

  it("has no end on a page that scrolls, whatever is longer than the element there", () => {
    const { element, around } = inBox("");
    expect(inReach(element, 5000)).toBe(true);
    around.style.overflowY = "auto";
    expect(inReach(element, 5000)).toBe(true);
    // Nor in a dialog that scrolls by itself.
    around.style.position = "fixed";
    expect(inReach(element, 5000)).toBe(true);
  });

  it("ends in a box with a fixed place that does not scroll", () => {
    const { element, around } = inBox("position: fixed");
    expect(inReach(element, 160)).toBe(false);
    // What is placed in a part of the page scrolls with it.
    placedIn(around, box(body, ""));
    expect(inReach(element, 160)).toBe(true);
    // The way to such a box leads out of a shadow tree.
    placedIn(around, null);
    box(around, "").attachShadow({ mode: "open" }).append(element);
    expect(inReach(element, 160)).toBe(false);
  });

  it("ends where a box cuts off what is too much", () => {
    const { element, around } = inBox("overflow-y: clip");
    expect(inReach(element, 200)).toBe(true);
    expect(inReach(element, 201)).toBe(false);
    // A script scrolls what is hidden, but shows no more of it at once than the box has room for.
    around.style.overflowY = "hidden";
    expect(inReach(element, 500)).toBe(true);
    expect(inReach(element, 501)).toBe(false);
  });
});

describe("a place that the content may end too early for", () => {
  /**
   * What scrolls, laid out by hand: it shows 740 pixels of a content that is
   * so many pixels high, and higher by a share of the room that is left.
   */
  function content(high: number, share: number, least = 0) {
    const scroller = document.createElement("div");
    let [scrolled, room] = [0, 0];
    const height = () => Math.max(least, high + share * room);
    const end = () => Math.max(0, height() - 740);
    Object.defineProperties(scroller, {
      scrollHeight: { get: () => Math.max(740, Math.round(height())) },
      scrollTop: { get: () => Math.min(scrolled, end()) },
    });
    const scrollTo = vi.fn(({ top = 0 }: ScrollToOptions) => {
      scrolled = Math.min(top, end());
    });
    Object.assign(scroller, { scrollTo });
    const rooms: number[] = [];
    const leave = (pixels: number) => {
      room = pixels;
      rooms.push(pixels);
    };
    const view = { scroller, shown: 740, height: 740, free: 740 };
    return { view, leave, rooms, scrollTo, scrolled: () => scroller.scrollTop };
  }

  it("takes no room where the content reaches there without it", () => {
    const page = content(1000, 1);
    reach(page.view, 260, 300, page.leave);
    expect(page.rooms).toEqual([0]);
    expect(page.scrolled()).toBe(260);
    expect(page.scrollTo).toHaveBeenCalledWith({ top: 260, behavior: "instant" });
  });

  it("takes what is missing, also of a content that is far lower than what shows it", () => {
    for (const high of [1000, 740, 420]) {
      const page = content(high, 1);
      const missing = 300 + 740 - high;
      reach(page.view, 300, missing, page.leave);
      expect(page.rooms).toEqual([0, missing]);
      expect(page.scrolled()).toBe(300);
    }
  });

  it("puts right a guess that is too low or too high", () => {
    const low = content(1000, 1);
    reach(low.view, 300, 15, low.leave);
    expect(low.rooms).toEqual([0, 15, 40]);
    expect(low.scrolled()).toBe(300);
    // The content of a zoomed page gets longer by a part of the room.
    const high = content(700, 0.8);
    reach(high.view, 100, 400, high.leave);
    expect(high.rooms).toEqual([0, 400, 220, 184]);
    expect(high.scrolled()).toBe(100);
  });

  it("leaves no room that would change nothing", () => {
    // The room lies in a box that has a fixed place over the page ...
    const page = content(1000, 0);
    reach(page.view, 260, 1220, page.leave);
    expect(page.rooms).toEqual([0]);
    // ... and here it ends above the end of the page.
    const beside = content(700, 1, 1000);
    reach(beside.view, 260, 90, beside.leave);
    expect(beside.rooms).toEqual([0]);
  });

  it("gives up a place that it does not reach, and the room with it", () => {
    const page = content(1000, 0);
    reach(page.view, 300, 50, page.leave);
    expect(page.rooms).toEqual([0, 50, 90, 130, 0]);
    expect(page.scrolled()).toBe(260);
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
