/*
 * The project `chromium-wide-font` runs the tests of the layout in DejaVu
 * Sans. They pass in any font, so they would not tell if the browser took
 * another one; this test does. It is skipped where the browser cannot be
 * given that font, and the project repeats the tests in the font of the
 * system there.
 */
import { expect, test } from "@playwright/test";
import { LAYOUT } from "./layout.js";

test("the page is drawn in the wide font", { tag: LAYOUT }, async ({ page }) => {
  test.skip(process.platform !== "linux", "the fonts are chosen by fontconfig on Linux only");
  test.skip(process.env.FONTCONFIG_FILE !== undefined, "FONTCONFIG_FILE names other fonts");
  await page.goto("./");
  const widths = await page.evaluate(() => {
    const context = document.createElement("canvas").getContext("2d");
    if (context === null) throw new Error("the browser has no canvas");
    const widthIn = (family: string) => {
      context.font = `100px ${family}`;
      return context.measureText("Reset, Check and Hint").width;
    };
    return {
      page: widthIn(getComputedStyle(document.documentElement).fontFamily),
      wide: widthIn('"DejaVu Sans", monospace'),
      other: widthIn("monospace"),
    };
  });
  test.skip(widths.wide === widths.other, "DejaVu Sans is not installed");
  expect(widths.page).toBe(widths.wide);
});
