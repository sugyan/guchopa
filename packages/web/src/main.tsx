import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import { App } from "./App.js";
import { createEngine } from "./engine/index.js";
import "guchopa-player/styles.css";
import "./app.css";

const root = document.getElementById("root");
if (root === null) throw new Error("The page has no #root element.");

// The engine is created once, outside React, and never changes. Its worker
// starts to load the WebAssembly module while React renders the page.
const engine = createEngine();

createRoot(root).render(
  <StrictMode>
    <App engine={engine} />
  </StrictMode>,
);
