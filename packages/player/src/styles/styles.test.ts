/*
 * The promises of the style sheet to a host page, checked on its syntax
 * tree: everything lives in one cascade layer and under the root class, every
 * name carries the prefix of the project, the palettes are complete and
 * nothing moves when the system asks for reduced motion.
 */
import {
  bundle,
  type Declaration,
  type MediaQuery,
  type Rule,
  type Selector,
  type StyleSheet,
} from "lightningcss";
import { readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { describe, expect, it } from "vitest";

const LAYER = "guchopa";
const ROOT = "guchopa-player";
const NO_MOTION_PREFERENCE = "(prefers-reduced-motion: no-preference)";
const DARK_SCHEME = "(prefers-color-scheme: dark)";

interface StyleEntry {
  /** The selectors of the rule, written out. */
  selectors: string[];
  parts: Selector[];
  declarations: Declaration[];
  important: number;
  /** The cascade layers around the rule, outermost first. */
  layers: string[];
  /** The media queries around the rule, outermost first. */
  media: string[];
}

interface Sheet {
  styles: StyleEntry[];
  keyframes: string[];
  /** At-rules and nesting that the checks below do not know how to judge. */
  unexpected: string[];
}

function selectorText(selector: Selector): string {
  return selector
    .map((part) => {
      switch (part.type) {
        case "combinator":
          return part.value === "descendant" ? " " : ` ${part.value} `;
        case "universal":
          return "*";
        case "class":
          return `.${part.name}`;
        case "type":
          return part.name;
        case "attribute":
          return part.operation ? `[${part.name}="${part.operation.value}"]` : `[${part.name}]`;
        case "pseudo-class":
          return part.kind === "not"
            ? `:not(${part.selectors.map(selectorText).join(", ")})`
            : `:${part.kind}`;
        case "pseudo-element":
          return `::${part.kind}`;
        default:
          return `<${part.type}>`;
      }
    })
    .join("");
}

function mediaText(query: MediaQuery): string {
  const { condition } = query;
  if (
    condition?.type === "feature" &&
    condition.value.type === "plain" &&
    condition.value.value.type === "ident"
  ) {
    return `(${condition.value.name}: ${condition.value.value.value})`;
  }
  return JSON.stringify(query);
}

function read(): Sheet {
  let parsed: StyleSheet | undefined;
  bundle({
    filename: join(import.meta.dirname, "index.css"),
    visitor: {
      StyleSheetExit(sheet) {
        parsed = sheet;
      },
    },
  });
  if (parsed === undefined) throw new Error("the style sheet was not read");

  const sheet: Sheet = { styles: [], keyframes: [], unexpected: [] };
  const visit = (rules: Rule[], layers: string[], media: string[]) => {
    for (const rule of rules) {
      switch (rule.type) {
        case "style": {
          const { selectors, declarations, rules: nested = [] } = rule.value;
          if (nested.length > 0) sheet.unexpected.push("nested rules");
          sheet.styles.push({
            selectors: selectors.map(selectorText),
            parts: selectors,
            declarations: declarations?.declarations ?? [],
            important: declarations?.importantDeclarations?.length ?? 0,
            layers,
            media,
          });
          break;
        }
        case "layer-block":
          visit(rule.value.rules, [...layers, (rule.value.name ?? []).join(".")], media);
          break;
        case "media":
          visit(rule.value.rules, layers, [
            ...media,
            rule.value.query.mediaQueries.map(mediaText).join(", "),
          ]);
          break;
        case "keyframes":
          sheet.keyframes.push(rule.value.name.value);
          break;
        case "ignored":
          // What is left of an `@import` once its file has been inlined.
          break;
        default:
          sheet.unexpected.push(`@${rule.type}`);
      }
    }
  };
  visit(parsed.rules, [], []);
  return sheet;
}

/** The name of the property a declaration sets. */
function propertyOf(declaration: Declaration): string {
  if (declaration.property === "custom") return declaration.value.name;
  if (declaration.property === "unparsed") return declaration.value.propertyId.property;
  return declaration.property;
}

/** Calls `visit` for every object inside a value of the syntax tree. */
function eachObject(node: unknown, visit: (object: Record<string, unknown>) => void): void {
  if (Array.isArray(node)) {
    for (const item of node) eachObject(item, visit);
  } else if (typeof node === "object" && node !== null) {
    visit(node as Record<string, unknown>);
    for (const value of Object.values(node)) eachObject(value, visit);
  }
}

/** The custom properties that a declaration reads through `var()`. */
function variablesIn(declaration: Declaration): string[] {
  const names: string[] = [];
  eachObject(declaration, (object) => {
    if (object.type !== "var") return;
    eachObject(object.value, (inner) => {
      if (typeof inner.ident === "string") names.push(inner.ident);
    });
  });
  return names;
}

/** Every identifier inside a declaration, such as the name of an animation. */
function identifiersIn(declaration: Declaration): string[] {
  const names: string[] = [];
  eachObject(declaration, (object) => {
    if (object.type === "ident" && typeof object.value === "string") names.push(object.value);
  });
  return names;
}

/** The names of the custom properties that a rule defines, in the order of the source. */
function customProperties(entry: StyleEntry | undefined): string[] {
  // The parser also files standard properties it has no type for under "custom".
  return (entry?.declarations ?? []).map(propertyOf).filter((name) => name.startsWith("--"));
}

/** The lengths in CSS pixels that the declarations of a property name, in the order of the source. */
function pixelsOf(entry: StyleEntry, property: string): number[] {
  const lengths: number[] = [];
  for (const declaration of entry.declarations) {
    if (propertyOf(declaration) !== property) continue;
    eachObject(declaration, ({ unit, value }) => {
      if (unit === "px" && typeof value === "number") lengths.push(value);
    });
  }
  return lengths;
}

/** The class of every list that a component draws, whichever game it is for. */
function listsOfComponents(): string[] {
  const directory = join(import.meta.dirname, "..", "components");
  return readdirSync(directory)
    .filter((name) => name.endsWith(".tsx") && !name.endsWith(".test.tsx"))
    .flatMap((name) => readFileSync(join(directory, name), "utf8").match(/<[ou]l\b[^>]*>/g) ?? [])
    .map((tag) => /className="([^" ]+)"/.exec(tag)?.[1] ?? tag);
}

const sheet = read();

describe("the style sheet", () => {
  it("consists of style rules, media queries and keyframes in cascade layers", () => {
    expect(sheet.unexpected).toEqual([]);
    expect(sheet.styles.length).toBeGreaterThan(50);
  });

  it("keeps every rule in the layer of the player", () => {
    expect(sheet.styles.filter((entry) => entry.layers.join("/") !== LAYER)).toEqual([]);
  });

  it("starts every selector at the root class", () => {
    const outside = sheet.styles.flatMap((entry) =>
      entry.parts.flatMap((selector, index) => {
        const [first] = selector;
        const scoped = first?.type === "class" && first.name === ROOT;
        return scoped ? [] : [entry.selectors[index]];
      }),
    );
    expect(outside).toEqual([]);
  });

  it("prefixes every class, custom property and animation", () => {
    const foreign = new Set<string>();
    for (const entry of sheet.styles) {
      eachObject(entry.parts, (part) => {
        if (part.type === "class" && typeof part.name === "string") {
          if (!part.name.startsWith("guchopa-")) foreign.add(`.${part.name}`);
        }
      });
      const properties = [...customProperties(entry), ...entry.declarations.flatMap(variablesIn)];
      for (const name of properties) if (!name.startsWith("--guchopa-")) foreign.add(name);
    }
    for (const name of sheet.keyframes) if (!name.startsWith("guchopa-")) foreign.add(name);
    expect([...foreign]).toEqual([]);
  });

  it("never uses !important, so a host can restyle everything", () => {
    expect(sheet.styles.filter((entry) => entry.important > 0)).toEqual([]);
  });

  it("draws no text of its own: a host could not say it in its words", () => {
    const drawn = sheet.styles.flatMap((entry) =>
      entry.declarations
        .filter((declaration) => propertyOf(declaration) === "content")
        .map((declaration) => JSON.stringify(declaration.value)),
    );
    const token = (type: string, value: string) => ({ type: "token", value: { type, value } });
    // What `unmarkedTexts` takes for a text: the separator, which is one of the messages.
    const separator = {
      type: "function",
      value: { name: "attr", arguments: [token("ident", "data-separator")] },
    };
    const allowed = [token("string", ""), token("ident", "none"), separator].map((value) =>
      JSON.stringify({ name: "content", value: [value] }),
    );
    expect(drawn.filter((value) => !allowed.includes(value))).toEqual([]);
    expect(drawn).toContain(allowed[2]);
  });

  it("sets itself what the reset of a host may take from its dialogs and lists", () => {
    // A reset in an earlier layer has a say only where this sheet has none.
    const sets = (name: string, property: string) =>
      sheet.styles.some(
        (entry) =>
          entry.media.length === 0 &&
          entry.selectors.includes(`.${ROOT} .${name}`) &&
          entry.declarations.some((declaration) => propertyOf(declaration) === property),
      );
    expect(sets("guchopa-dialog", "margin")).toBe(true);
    const lists = listsOfComponents();
    expect(lists).toEqual(
      expect.arrayContaining(["guchopa-help-rules", "guchopa-hint-list", "guchopa-app-summary"]),
    );
    for (const list of lists) expect(sets(list, "list-style"), list).toBe(true);
  });

  it("only reads custom properties that it defines", () => {
    const defined = new Set(sheet.styles.flatMap(customProperties));
    // Set by the components as inline styles.
    const inline = [
      "--guchopa-n",
      "--guchopa-x",
      "--guchopa-y",
      "--guchopa-w",
      "--guchopa-h",
      "--guchopa-wave",
      "--guchopa-hint-room",
      "--guchopa-hint-view",
      "--guchopa-hint-kept",
    ];
    for (const name of inline) defined.add(name);
    const unknown = new Set(
      sheet.styles.flatMap((entry) =>
        entry.declarations.flatMap(variablesIn).filter((name) => !defined.has(name)),
      ),
    );
    expect([...unknown]).toEqual([]);
  });

  it("draws the outline of a cell inside the cell, where the frame of the board shows it whole", () => {
    const outlined = sheet.styles.filter(
      ({ selectors, declarations }) =>
        selectors.some((selector) => selector.includes(".guchopa-cell[")) &&
        declarations.some((declaration) => propertyOf(declaration) === "outline"),
    );
    // The cells that are about to change, and the one that a what-if assumes.
    expect(outlined.length).toBeGreaterThanOrEqual(2);
    for (const entry of outlined) {
      const [width = NaN] = pixelsOf(entry, "outline");
      const [offset = NaN] = pixelsOf(entry, "outline-offset");
      expect(offset, entry.selectors.join()).toBeLessThanOrEqual(-width);
    }
  });

  it("leaves room for the frame of a way at the edge of the text that scrolls", () => {
    const ways = sheet.styles.filter(({ selectors }) =>
      selectors.some((selector) => selector.includes(".guchopa-hint-way")),
    );
    const widths = ways.flatMap((entry) => pixelsOf(entry, "outline"));
    const units = sheet.styles.find(({ selectors }) =>
      selectors.includes(`.${ROOT} .guchopa-hint-units`),
    );
    const paddings = units === undefined ? [] : pixelsOf(units, "padding");
    expect(widths.length).toBeGreaterThan(0);
    expect(paddings).toHaveLength(4);
    expect(Math.min(...paddings)).toBeGreaterThanOrEqual(Math.max(...widths));
  });

  it("moves nothing unless the system has no preference about motion", () => {
    const moving = sheet.styles.filter(
      (entry) =>
        !entry.media.includes(NO_MOTION_PREFERENCE) &&
        entry.declarations.some((declaration) =>
          /^(animation|transition)/.test(propertyOf(declaration)),
        ),
    );
    expect(moving.map((entry) => entry.selectors)).toEqual([]);
  });

  it("names a defined animation wherever it animates", () => {
    const animated = sheet.styles.flatMap((entry) =>
      entry.declarations
        .filter((declaration) => propertyOf(declaration) === "animation")
        .map((declaration) => ({
          selectors: entry.selectors,
          known: identifiersIn(declaration).some((name) => sheet.keyframes.includes(name)),
        })),
    );
    expect(animated.length).toBeGreaterThan(0);
    expect(animated.filter(({ known }) => !known)).toEqual([]);
    expect(new Set(sheet.keyframes).size).toBe(sheet.keyframes.length);
  });

  it("lets the hands hop on a board that celebrates and on no other", () => {
    // `celebrate={false}` of the player rests on this selector: a solved board
    // carries `data-solved` in every case and `data-celebrating` only by default.
    const hopping = sheet.styles.filter((entry) =>
      entry.declarations.some(
        (declaration) =>
          propertyOf(declaration) === "animation" &&
          identifiersIn(declaration).includes("guchopa-cheer"),
      ),
    );
    expect(hopping.map((entry) => entry.selectors)).toEqual([
      [".guchopa-player .guchopa-board[data-celebrating] .guchopa-glyph"],
    ]);
  });

  it("defines the same dark palette for the system setting and for the attribute", () => {
    const light = sheet.styles.find(
      (entry) => entry.selectors.join() === `.${ROOT}` && entry.media.length === 0,
    );
    const system = sheet.styles.find(
      (entry) =>
        entry.selectors.join() === `.${ROOT}:not([data-theme="light"])` &&
        entry.media.join() === DARK_SCHEME,
    );
    const fixed = sheet.styles.find(
      (entry) =>
        entry.selectors.join() === `.${ROOT}[data-theme="dark"]` && entry.media.length === 0,
    );
    expect(system?.declarations.length).toBeGreaterThan(0);
    expect(fixed?.declarations).toEqual(system?.declarations);

    // The dark palette replaces every colour of the light one, and nothing else.
    const colours = customProperties(light).filter((name) => name.startsWith("--guchopa-color-"));
    expect(colours.length).toBeGreaterThan(10);
    expect(customProperties(system)).toEqual(colours);
  });
});

/** The colours that a block of the token file sets, by the name after `--guchopa-color-`. */
function palette(block: string): Map<string, string> {
  return new Map(
    [...block.matchAll(/--guchopa-color-([a-z]+): (#[0-9a-f]{6});/g)].map(
      ([, name = "", value = ""]) => [name, value] as const,
    ),
  );
}

/** The relative luminance of a colour as WCAG defines it. */
function luminance(colour: string): number {
  const [red = 0, green = 0, blue = 0] = [1, 3, 5].map((at) => {
    const channel = parseInt(colour.slice(at, at + 2), 16) / 255;
    return channel <= 0.03928 ? channel / 12.92 : ((channel + 0.055) / 1.055) ** 2.4;
  });
  return 0.2126 * red + 0.7152 * green + 0.0722 * blue;
}

/** `share` percent of a colour over another one. */
function mixed(colour: string, ground: string, share: number): string {
  const channels = [1, 3, 5].map((at) => {
    const [over = 0, under = 0] = [colour, ground].map((item) =>
      parseInt(item.slice(at, at + 2), 16),
    );
    return Math.round((over * share + under * (100 - share)) / 100);
  });
  return `#${channels.map((channel) => channel.toString(16).padStart(2, "0")).join("")}`;
}

describe("the palettes", () => {
  const tokens = readFileSync(join(import.meta.dirname, "tokens.css"), "utf8");
  const [light = "", dark = ""] = tokens.split("@media (prefers-color-scheme: dark)");
  const palettes = [
    { name: "light", colours: palette(light) },
    { name: "dark", colours: palette(dark.slice(0, dark.indexOf("}"))) },
  ];

  /** The contrast ratio of two colours of a palette. */
  const contrast = (colours: Map<string, string>, one: string, other: string): number => {
    const [high = 0, low = 0] = [one, other]
      .map((name) => {
        const colour = colours.get(name);
        if (colour === undefined) throw new Error(`no colour ${name}`);
        return luminance(colour);
      })
      .sort((a, b) => b - a);
    return (high + 0.05) / (low + 0.05);
  };

  it.each(palettes)("$name: a shape that carries meaning stands out by 3 to 1", ({ colours }) => {
    expect(colours.size).toBeGreaterThan(10);
    // A hand on an empty cell and on a given one.
    for (const hand of ["rock", "paper", "scissors"]) {
      for (const fill of ["cell", "given"]) {
        expect(contrast(colours, hand, fill), `${hand} on ${fill}`).toBeGreaterThanOrEqual(3);
      }
    }
    // The outline of an empty cell and of a field on the page, and a sign on the board.
    expect(contrast(colours, "line", "bg")).toBeGreaterThanOrEqual(3);
    expect(contrast(colours, "sign", "bg")).toBeGreaterThanOrEqual(3);
    for (const mark of ["hint", "error", "select"]) {
      expect(contrast(colours, mark, "cell"), mark).toBeGreaterThanOrEqual(3);
    }
  });

  it.each(palettes)(
    "$name: a hand on a cell that a hint marks stands out as well",
    ({ colours }) => {
      const [, share] =
        /\[data-highlight="cell"\] \{[^}]*color-mix\(in srgb, var\(--guchopa-color-hint\) (\d+)%/.exec(
          readFileSync(join(import.meta.dirname, "board.css"), "utf8"),
        ) ?? [];
      const [hint = "", cell = ""] = [colours.get("hint"), colours.get("cell")];
      const marked = new Map([...colours, ["marked", mixed(hint, cell, Number(share))]]);
      for (const hand of ["rock", "paper", "scissors"]) {
        expect(contrast(marked, hand, "marked"), hand).toBeGreaterThanOrEqual(3);
      }
      // One that is crossed out has the same colour: the line through it tells it apart.
      const struck = sheet.styles.filter(({ selectors }) =>
        selectors.some((selector) => selector.includes("[data-struck]")),
      );
      expect(struck.length).toBeGreaterThan(0);
      expect(struck.flatMap(({ declarations }) => declarations.map(propertyOf))).not.toContain(
        "opacity",
      );
    },
  );

  it.each(palettes)("$name: text can be read at 4.5 to 1", ({ colours }) => {
    for (const text of ["text", "muted"]) {
      for (const ground of ["bg", "surface"]) {
        expect(contrast(colours, text, ground), `${text} on ${ground}`).toBeGreaterThanOrEqual(4.5);
      }
    }
  });
});
