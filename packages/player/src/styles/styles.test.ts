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

  it("only reads custom properties that it defines", () => {
    const defined = new Set(sheet.styles.flatMap(customProperties));
    // Set by the components as inline styles.
    const inline = [
      "--guchopa-n",
      "--guchopa-x",
      "--guchopa-y",
      "--guchopa-wave",
      "--guchopa-hint-room",
    ];
    for (const name of inline) defined.add(name);
    const unknown = new Set(
      sheet.styles.flatMap((entry) =>
        entry.declarations.flatMap(variablesIn).filter((name) => !defined.has(name)),
      ),
    );
    expect([...unknown]).toEqual([]);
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
