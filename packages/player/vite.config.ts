import { Features } from "lightningcss";
import { fileURLToPath } from "node:url";
import { defineConfig } from "vitest/config";

function source(path: string): string {
  return fileURLToPath(new URL(`src/${path}`, import.meta.url));
}

export default defineConfig({
  css: {
    // Lightning CSS inlines the imports of the style sheet into one file.
    transformer: "lightningcss",
    lightningcss: {
      // The style sheet sets `color-scheme` but never calls `light-dark()`,
      // so it needs none of the helper properties for that function.
      exclude: Features.LightDark,
    },
  },
  build: {
    lib: {
      entry: {
        index: source("index.ts"),
        "testing/index": source("testing/index.ts"),
        // The style sheet is an entry of its own: hosts import it explicitly.
        styles: source("styles/index.css"),
      },
      formats: ["es"],
    },
    rolldownOptions: {
      external: [/^react(-dom)?(\/.*)?$/],
      output: {
        // One file per module, next to its type declarations.
        preserveModules: true,
        preserveModulesRoot: "src",
      },
    },
    cssCodeSplit: true,
    // Whoever bundles the package minifies it; until then it stays readable.
    minify: false,
    cssMinify: false,
    sourcemap: true,
  },
  test: {
    environment: "happy-dom",
    setupFiles: ["src/test-setup.ts"],
  },
});
