import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./styles/global.css";
import { App } from "./App";
import { MiniPlayerWindow } from "./components/MiniPlayerWindow";

const isMiniPlayer =
  typeof window !== "undefined" &&
  window.location.hash.startsWith("#/mini-player");

const rootEl = document.getElementById("root");
if (rootEl) {
  createRoot(rootEl).render(
    <StrictMode>
      {isMiniPlayer ? <MiniPlayerWindow /> : <App />}
    </StrictMode>,
  );
}
