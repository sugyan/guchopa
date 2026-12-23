import { afterEach, describe, expect, it, vi } from "vitest";
import { focusInView, inReach, keepPlace, show, viewOf } from "./view.js";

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
  /** The view of something that shows so many pixels, all of them free. */
  const whole = (height: number) => ({ height, free: height });

  it("is the window where nothing around it scrolls", () => {
    window.innerHeight = 740;
    const inner = box(box(body, ""), "");
    expect(viewOf(inner)).toEqual(whole(740));
  });

  it("is that of the nearest box with more content than it shows", () => {
    window.innerHeight = 740;
    const outer = box(body, "overflow-y: auto");
    measures(outer, 684, 1200);
    const scroll = box(outer, "overflow-y: scroll");
    measures(scroll, 500, 900);
    expect(viewOf(box(scroll, ""))).toEqual(whole(500));

    // One that has grown with its content, one that cannot scroll, one that only scrolls sideways.
    measures(scroll, 900, 900);
    const clipped = box(scroll, "overflow-y: hidden");
    measures(clipped, 100, 900);
    const wide = box(clipped, "overflow-x: auto; overflow-y: auto");
    measures(wide, 900, 900);
    expect(viewOf(box(wide, ""))).toEqual(whole(684));
  });

  it("is no higher than the window", () => {
    window.innerHeight = 740;
    const outer = box(body, "overflow-y: auto");
    measures(outer, 1000, 1200);
    expect(viewOf(box(outer, ""))).toEqual(whole(740));
  });

  it("is that of a box beyond the shadow tree in which the element stands", () => {
    window.innerHeight = 740;
    const outer = box(body, "overflow-y: auto");
    measures(outer, 684, 1200);
    const host = box(outer, "");
    const root = host.attachShadow({ mode: "open" });
    const inner = document.createElement("div");
    root.append(inner);
    expect(viewOf(inner)).toEqual(whole(684));
    // The box can also be in there, around the slot for what the host has as its content.
    const around = document.createElement("div");
    around.style.overflowY = "auto";
    measures(around, 400, 1200);
    const slot = document.createElement("slot");
    around.append(slot);
    root.append(around);
    const content = box(host, "");
    Object.defineProperty(content, "assignedSlot", { value: slot });
    expect(viewOf(content)).toEqual(whole(400));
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
      expect(viewOf(inner)).toEqual(whole(740));
    }
    // It has its place in a box that has a `transform`, for example, and scrolls with it.
    placedIn(dialog, outer);
    expect(viewOf(inner)).toEqual(whole(684));
    measures(dialog, 700, 900);
    expect(viewOf(inner)).toEqual(whole(700));
  });

  it("is that of the body only on a page that has an overflow of its own", () => {
    window.innerHeight = 740;
    const inner = box(body, "");
    page.style.overflow = "visible";
    body.style.overflowY = "auto";
    measures(body, 700, 1200);
    expect(viewOf(inner)).toEqual(whole(740));
    page.style.overflow = "hidden";
    expect(viewOf(inner)).toEqual(whole(700));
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
    expect(viewOf(box(outer, ""))).toEqual({ height: 600, free: 600 - 56 - 60 });
  });

  it("does not take half of the view for a bar", () => {
    window.innerHeight = 740;
    page.style.setProperty("scroll-padding-top", "40%");
    expect(viewOf(box(body, ""))).toEqual({ height: 740, free: 444 });
    page.style.setProperty("scroll-padding-top", "50%");
    expect(viewOf(box(body, ""))).toEqual(whole(740));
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

describe("keeping the page where it is", () => {
  /**
   * A box around an element, laid out by hand: it shows 740 pixels of a
   * content that is so many pixels high, and higher by a share of the room
   * that is left under it, which is `lent` at first. With `fromEnd` it counts
   * from its end.
   */
  function content(
    high: number,
    {
      at,
      lent,
      share = 1,
      least = 0,
      fromEnd = false,
    }: {
      at: number;
      lent: number;
      share?: number;
      least?: number;
      fromEnd?: boolean;
    },
  ) {
    const scroller = box(body, "");
    let room = lent;
    const height = () => Math.max(740, least, high + share * room);
    const end = () => height() - 740;
    const origin = () => (fromEnd ? end() : 0);
    let scrolled = at - origin();
    /** The box falls back when its content ends too early for its place. */
    const top = () => {
      scrolled = Math.min(Math.max(scrolled, -origin()), end() - origin());
      return scrolled;
    };
    Object.defineProperties(scroller, {
      clientHeight: { get: () => 740 },
      scrollHeight: { get: () => Math.round(height()) },
      scrollTop: { get: top },
    });
    const scrollTo = vi.fn((options: ScrollToOptions) => {
      scrolled = options.top ?? 0;
    });
    Object.assign(scroller, { scrollTo });
    const rooms: number[] = [];
    const leave = (pixels: number) => {
      room = pixels;
      rooms.push(pixels);
      top();
    };
    return {
      scroller,
      scrollTo,
      rooms,
      keep: () => {
        keepPlace(box(scroller, ""), lent, leave);
      },
      /** How far down the content it is scrolled. */
      at: () => origin() + top(),
    };
  }

  it("takes no room where the content is long enough without it", () => {
    const page = content(1000, { at: 260, lent: 200 });
    page.keep();
    expect(page.rooms).toEqual([0]);
    expect(page.at()).toBe(260);
    expect(page.scrollTo).toHaveBeenCalledWith({ top: 260, behavior: "instant" });
  });

  it("takes what is missing, also of a content that is far lower than what shows it", () => {
    for (const high of [1000, 740, 420]) {
      const page = content(high, { at: 300, lent: 700 });
      page.keep();
      expect(page.rooms).toEqual([0, 300 + 740 - high]);
      expect(page.at()).toBe(300);
    }
  });

  it("puts right how much it takes where the content is drawn smaller or larger than the room", () => {
    const small = content(700, { at: 100, lent: 500, share: 0.8 });
    small.keep();
    expect(small.at()).toBe(100);
    expect(small.rooms.at(-1)).toBeGreaterThanOrEqual(175);
    expect(small.rooms.at(-1)).toBeLessThan(180);
    const large = content(700, { at: 100, lent: 400, share: 1.25 });
    large.keep();
    expect(large.at()).toBe(100);
    expect(large.rooms.at(-1)).toBeGreaterThanOrEqual(112);
    expect(large.rooms.at(-1)).toBeLessThan(120);
  });

  it("leaves no room that would change nothing", () => {
    // The room lies in a box that has a fixed place over the page ...
    const page = content(1000, { at: 260, lent: 200, share: 0 });
    page.keep();
    expect(page.rooms).toEqual([0]);
    // ... and here it ends above the end of the page.
    const beside = content(700, { at: 260, lent: 200, least: 1000 });
    beside.keep();
    expect(beside.rooms).toEqual([0]);
  });

  it("gives up a place that it does not come back to, and the room with it", () => {
    const page = content(1000, { at: 300, lent: 100 });
    // Such as a page that stops only at places of its own.
    page.scrollTo.mockImplementation(() => undefined);
    page.keep();
    expect(page.rooms.length).toBeGreaterThan(2);
    expect(page.rooms.at(-1)).toBe(0);
  });

  it("stays a pixel away from the end of a list that starts there", () => {
    const list = content(900, { at: 300, lent: 400, fromEnd: true });
    expect(list.scroller.scrollTop).toBe(-260);
    list.keep();
    expect(list.at()).toBe(300);
    expect(list.scroller.scrollTop).toBe(-1);
    expect(list.rooms).toEqual([0, 140, 141]);
    // There is enough under the place without any room.
    const long = content(2000, { at: 300, lent: 400, fromEnd: true });
    long.keep();
    expect(long.at()).toBe(300);
    expect(long.rooms).toEqual([0]);
  });

  it("asks the nearest box that is scrolled, also one that no hand can scroll", () => {
    const outer = content(1000, { at: 200, lent: 0 });
    const still = box(outer.scroller, "overflow-y: auto");
    measures(still, 740, 1200);
    const rooms: number[] = [];
    keepPlace(box(still, ""), 100, (room) => rooms.push(room));
    expect(outer.scrollTo).toHaveBeenCalledTimes(1);
    const hidden = content(1000, { at: 300, lent: 100 });
    hidden.scroller.style.overflowY = "hidden";
    hidden.keep();
    expect(hidden.rooms).toEqual([0, 40]);
  });

  it("asks what stands for the window where no box is scrolled, or else the window", () => {
    window.innerHeight = 740;
    const element = box(body, "");
    const rooms: number[] = [];
    const leave = (room: number) => rooms.push(room);
    // The body does so on a page without a doctype.
    const page = content(1000, { at: 260, lent: 0 });
    Object.defineProperty(document, "scrollingElement", {
      configurable: true,
      value: page.scroller,
    });
    const scrollTo = vi.spyOn(window, "scrollTo").mockImplementation(() => undefined);
    keepPlace(element, 100, leave);
    expect(page.scrollTo).toHaveBeenCalledWith({ top: 260, behavior: "instant" });
    expect(scrollTo).not.toHaveBeenCalled();
    expect(rooms).toEqual([0]);
    // Nothing does where that body has an overflow of its own as well.
    Object.defineProperty(document, "scrollingElement", { configurable: true, value: null });
    const scrollY = vi.spyOn(window, "scrollY", "get").mockReturnValue(120);
    measures(document.documentElement, 740, 860);
    keepPlace(element, 100, leave);
    expect(scrollTo).toHaveBeenCalledWith({ top: 120, behavior: "instant" });
    expect(rooms).toEqual([0, 0]);
    scrollY.mockRestore();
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
