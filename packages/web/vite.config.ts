import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  // The path the page is served under, for hosts that do not serve it from
  // the root of their domain.
  base: process.env.BASE_PATH ?? "/",
  plugins: [react()],
  // The script is built without the license comments of the packages in it, such
  // as React's. Their licenses go into a file that is published with it. By
  // default that is .vite/license.md, and the upload to GitHub Pages leaves out
  // what starts with a dot.
  build: { license: { fileName: "licenses.txt" } },
  // guchopa-wasm looks for its .wasm file beside itself, where a bundle would
  // not have it.
  optimizeDeps: { exclude: ["guchopa-wasm"] },
  // The development server reads that package from there.
  server: { fs: { allow: [".", "../../crates/guchopa-wasm/pkg"] } },
});
