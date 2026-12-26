import { afterEach, describe, expect, it, vi } from "vitest";
import { focusInView, inReach, keepPlace, scaleOf, show, showWithRoom, viewOf } from "./view.js";

/** Adds an element with a style to another one. */
function box(parent: Element, style: string): HTMLElement {
  const element = document.createElement("div");
  element.style.cssText = style;
  parent.append(element);
  return element;
}

/**
 * Nothing is laid out here: how much an element shows of how much content, and
 * where in the window it begins, is given by hand.
 */
function measures(element: Element, clientHeight: number, scrollHeight: number, top = 0) {
  Object.defineProperties(element, {
    clientHeight: { configurable: true, value: clientHeight },
    scrollHeight: { configurable: true, value: scrollHeight },
  });
  vi.spyOn(element, "getBoundingClientRect").mockReturnValue(
    new DOMRect(0, top, 328, clientHeight),
  );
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
  /** The view of something that shows so many pixels from the top of the window on, all of them free. */
  const whole = (height: number) => ({ height, free: height, top: 0, bottom: height });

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

  it("begins and ends where the box does, but not outside of the window", () => {
    window.innerHeight = 740;
    const outer = box(body, "overflow-y: auto");
    const inner = box(outer, "");
    for (const [begins, top, bottom] of [
      [120, 120, 620],
      [-60, 0, 440],
      [400, 400, 740],
    ] as const) {
      measures(outer, 500, 1200, begins);
      expect(viewOf(inner)).toEqual({ height: 500, free: 500, top, bottom });
    }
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
    expect(viewOf(box(outer, ""))).toEqual({ ...whole(600), free: 600 - 56 - 60 });
  });

  it("does not take half of the view for a bar", () => {
    window.innerHeight = 740;
    page.style.setProperty("scroll-padding-top", "40%");
    expect(viewOf(box(body, ""))).toEqual({ ...whole(740), free: 444 });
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

describe("the scale of an element", () => {
  it("is what a pixel of the layout takes in the window", () => {
    const element = box(body, "");
    const scale = (drawn: number, laidOut: number) => {
      vi.spyOn(element, "getBoundingClientRect").mockReturnValue(new DOMRect(0, 0, 328, drawn));
      Object.defineProperty(element, "offsetHeight", { configurable: true, value: laidOut });
      return scaleOf(element);
    };
    expect(scale(450, 500)).toBe(0.9);
    expect(scale(550, 500)).toBe(1.1);
    // The layout tells whole pixels only.
    expect(scale(500.5, 501)).toBe(1);
    expect(scale(500.4, 500)).toBe(1);
    // Nothing is laid out, or nothing is drawn.
    expect(scale(500, 0)).toBe(1);
    expect(scale(0, 500)).toBe(1);
  });
});

describe("showing an element that the page may end too early for", () => {
  /**
   * A box around an element, laid out by hand: it shows 740 pixels of a
   * content that is so many pixels high, and higher by a share of the room
   * that is left under it. The element is in view once the box is scrolled
   * down by `goal`. With `fromEnd` the box counts from its end, with `along`
   * it keeps what the room pushes down in its place, and with `stops` it goes
   * back only to places that are so many pixels apart.
   */
  function content(
    high: number,
    {
      goal,
      share = 1,
      least = 0,
      fromEnd = false,
      along = false,
      stops = 0,
    }: {
      goal: number;
      share?: number;
      least?: number;
      fromEnd?: boolean;
      along?: boolean;
      stops?: number;
    },
  ) {
    const scroller = box(body, "");
    const element = box(scroller, "");
    let room = 0;
    const height = () => Math.max(740, least, high + share * room);
    const end = () => height() - 740;
    const origin = () => (fromEnd ? end() : 0);
    let scrolled = 0;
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
    const scrollTo = vi.fn(({ top: place = 0 }: ScrollToOptions) => {
      scrolled = stops > 0 ? stops * Math.floor(place / stops) : place;
    });
    Object.assign(scroller, { scrollTo });
    const showElement = () => {
      scrolled = goal - origin();
      top();
    };
    vi.spyOn(element, "scrollIntoView").mockImplementation(showElement);
    const rooms: number[] = [];
    return {
      element,
      scroller,
      scrollTo,
      showElement,
      rooms,
      leave: (pixels: number) => {
        if (along) scrolled += pixels - room;
        room = pixels;
        rooms.push(pixels);
        top();
      },
      /** How far down the content it is scrolled. */
      at: () => origin() + top(),
    };
  }

  type Content = ReturnType<typeof content>;

  /** Puts a box into a window that scrolls as well. Both get longer by the room that this leaves. */
  function inWindow(box: Content, page: Content) {
    Object.defineProperty(document, "scrollingElement", {
      configurable: true,
      value: page.scroller,
    });
    const showInBoth = () => {
      box.showElement();
      page.showElement();
    };
    const scroll = vi.spyOn(box.element, "scrollIntoView").mockImplementation(showInBoth);
    const leave = (room: number) => {
      box.leave(room);
      page.leave(room);
    };
    return { scroll, showInBoth, leave };
  }

  it("takes no room where the content is long enough without it", () => {
    const page = content(1000, { goal: 260 });
    showWithRoom(page.element, 200, page.leave);
    expect(page.rooms).toEqual([200, 0]);
    expect(page.at()).toBe(260);
    expect(page.scrollTo).toHaveBeenCalledWith({ top: 260, behavior: "instant" });
  });

  it("takes what is missing, also of a content that is far lower than what shows it", () => {
    for (const high of [1000, 740, 420]) {
      const page = content(high, { goal: 300 });
      showWithRoom(page.element, 700, page.leave);
      expect(page.rooms).toEqual([700, 0, 300 + 740 - high]);
      expect(page.at()).toBe(300);
    }
  });

  it("puts right how much it takes where the content is drawn smaller or larger than the room", () => {
    const small = content(700, { goal: 100, share: 0.8 });
    showWithRoom(small.element, 500, small.leave);
    expect(small.at()).toBe(100);
    expect(small.rooms.at(-1)).toBeGreaterThanOrEqual(175);
    expect(small.rooms.at(-1)).toBeLessThan(180);
    const large = content(700, { goal: 100, share: 1.25 });
    showWithRoom(large.element, 400, large.leave);
    expect(large.at()).toBe(100);
    expect(large.rooms.at(-1)).toBeGreaterThanOrEqual(112);
    expect(large.rooms.at(-1)).toBeLessThan(120);
  });

  it("leaves no room that would change nothing", () => {
    // The room lies in a box that has a fixed place over the page ...
    const page = content(1000, { goal: 300, share: 0 });
    showWithRoom(page.element, 200, page.leave);
    expect(page.rooms).toEqual([200, 0]);
    expect(page.at()).toBe(260);
    // ... and here it ends above the end of the page.
    const beside = content(700, { goal: 260, least: 1000 });
    showWithRoom(beside.element, 200, beside.leave);
    expect(beside.rooms).toEqual([200, 0]);
  });

  it("takes no room for the part of a pixel that a page does not scroll by", () => {
    // Without any room the page ends that much above the place, or it has the room and stops there.
    const page = content(1000, { goal: 260.4 });
    showWithRoom(page.element, 200, page.leave);
    expect(page.rooms).toEqual([200, 0]);
    const short = content(900, { goal: 300.4, stops: 1 });
    showWithRoom(short.element, 200, short.leave);
    expect(short.rooms).toEqual([200, 0, 141]);
    expect(short.at()).toBe(300);
  });

  it("gives up a place that it does not come back to, and the room with it", () => {
    const page = content(1000, { goal: 300 });
    // Such as a page that stops only at places of its own.
    page.scrollTo.mockImplementation(() => undefined);
    showWithRoom(page.element, 100, page.leave);
    expect(page.rooms.length).toBeGreaterThan(3);
    expect(page.rooms.at(-1)).toBe(0);
  });

  it("goes as near to a place that it gives up as it can without the room", () => {
    // The browser follows what the room pushes down, also when that is taken away again.
    const page = content(1200, { goal: 250, along: true, stops: 100 });
    showWithRoom(page.element, 100, page.leave);
    expect(page.rooms.length).toBeGreaterThan(3);
    expect(page.rooms.at(-1)).toBe(0);
    expect(page.at()).toBe(200);
  });

  it("stays where it is when the browser follows what the room pushes down", () => {
    const page = content(1000, { goal: 120, along: true });
    // The element is in view after the first step already, so the second one does not scroll.
    vi.spyOn(page.element, "scrollIntoView")
      .mockImplementationOnce(() => {
        page.scroller.scrollTo({ top: 120 });
      })
      .mockImplementation(() => undefined);
    showWithRoom(page.element, 200, page.leave);
    expect(page.at()).toBe(120);
    expect(page.rooms).toEqual([200, 0]);
  });

  it("stays a pixel away from the end of a list that starts there", () => {
    const list = content(900, { goal: 300, fromEnd: true });
    showWithRoom(list.element, 400, list.leave);
    expect(list.at()).toBe(300);
    expect(list.scroller.scrollTop).toBe(-1);
    expect(list.rooms).toEqual([400, 0, 141]);
    // There is enough under the place without any room.
    const long = content(2000, { goal: 300, fromEnd: true });
    showWithRoom(long.element, 400, long.leave);
    expect(long.at()).toBe(300);
    expect(long.rooms).toEqual([400, 0]);
  });

  it("asks the nearest box that is scrolled, also one that no hand can scroll", () => {
    const outer = content(1000, { goal: 200 });
    outer.scroller.style.overflowY = "hidden";
    const still = box(outer.scroller, "overflow-y: auto");
    measures(still, 740, 1200);
    still.append(outer.element);
    showWithRoom(outer.element, 100, outer.leave);
    expect(outer.scrollTo).toHaveBeenCalledTimes(2);
    expect(outer.rooms).toEqual([100, 0]);
  });

  it("leaves the room for the page around a box that comes back without any", () => {
    const page = content(700, { goal: 260 });
    // What sticks out of this box gives it a few pixels to scroll.
    const card = box(page.scroller, "overflow-y: hidden");
    measures(card, 688, 700);
    card.scrollTop = 12;
    const back = vi.spyOn(card, "scrollTo");
    card.append(page.element);
    showWithRoom(page.element, 400, page.leave);
    expect(page.rooms).toEqual([400, 0, 300]);
    expect(page.at()).toBe(260);
    // It goes back to its place as well, whatever the room does there.
    expect(back).toHaveBeenCalledTimes(3);
    for (const [options] of back.mock.calls) {
      expect(options).toEqual({ top: 12, behavior: "instant" });
    }
  });

  it("takes what the nearest box is short of where the window around it is short as well", () => {
    const box = content(700, { goal: 100 });
    const page = content(800, { goal: 260 });
    const { leave } = inWindow(box, page);
    showWithRoom(box.element, 240, leave);
    // The window would take 200 pixels. It goes as far as it can with what the box takes.
    expect(box.rooms).toEqual([240, 0, 140]);
    expect(box.at()).toBe(100);
    expect(page.at()).toBe(200);
  });

  it("goes back everywhere when the browser follows what the room pushes down", () => {
    const box = content(1000, { goal: 60 });
    const page = content(1000, { goal: 120, along: true });
    const { scroll, showInBoth, leave } = inWindow(box, page);
    // The element is in view after the first step already, so the second one does not scroll.
    scroll.mockImplementation(() => undefined).mockImplementationOnce(showInBoth);
    showWithRoom(box.element, 200, leave);
    expect(box.at()).toBe(60);
    expect(page.at()).toBe(120);
    expect(box.rooms).toEqual([200, 0]);
  });

  it("asks what stands for the window where no box is scrolled, or else the window", () => {
    window.innerHeight = 740;
    const element = box(body, "");
    vi.spyOn(element, "scrollIntoView").mockImplementation(() => undefined);
    const rooms: number[] = [];
    const leave = (room: number) => rooms.push(room);
    const scrollTo = vi.spyOn(window, "scrollTo").mockImplementation(() => undefined);
    // The body stands for it on a page without a doctype.
    const page = content(1000, { goal: 260 });
    page.element.scrollIntoView();
    Object.defineProperty(document, "scrollingElement", {
      configurable: true,
      value: page.scroller,
    });
    showWithRoom(element, 100, leave);
    expect(page.scrollTo).toHaveBeenCalledWith({ top: 260, behavior: "instant" });
    expect(scrollTo).not.toHaveBeenCalled();
    expect(rooms).toEqual([100, 0]);
    // Nothing does where that body has an overflow of its own as well.
    Object.defineProperty(document, "scrollingElement", { configurable: true, value: null });
    vi.spyOn(window, "scrollY", "get").mockReturnValue(120);
    showWithRoom(element, 100, leave);
    expect(scrollTo).toHaveBeenCalledWith({ top: 120, behavior: "instant" });
    expect(rooms).toEqual([100, 0, 100, 0]);
  });
});

describe("keeping the place of a page", () => {
  /** A box that is scrolled so far, and an element in it. */
  function scrolledBy(top: number) {
    const scroller = box(body, "");
    measures(scroller, 740, 2000);
    scroller.scrollTop = top;
    return { scroller, element: box(scroller, ""), scrollTo: vi.spyOn(scroller, "scrollTo") };
  }

  it("goes back in a list that counts from its end, however long that has become", () => {
    const { scroller, element, scrollTo } = scrolledBy(-400);
    keepPlace(element, () => {
      measures(scroller, 740, 1900);
      scroller.scrollTop = -900;
    });
    // The place is 860 pixels down the content.
    expect(scroller.scrollTop).toBe(-300);
    expect(scrollTo.mock.calls).toEqual([[{ top: -300, behavior: "instant" }]]);
  });

  it("scrolls nothing else, since the browser would forget what it holds in place", () => {
    const list = scrolledBy(-400);
    const page = scrolledBy(120);
    list.element.append(page.scroller);
    const ofWindow = vi.spyOn(window, "scrollTo");
    keepPlace(page.element, () => {
      page.scroller.scrollTop = 90;
    });
    // The list has not moved.
    for (const scrollTo of [list.scrollTo, page.scrollTo, ofWindow]) {
      expect(scrollTo).not.toHaveBeenCalled();
    }
    expect(page.scroller.scrollTop).toBe(90);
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
