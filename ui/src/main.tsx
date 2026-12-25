import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./styles/global.css";
import { App } from "./App";
import { MiniPlayerWindow } from "./components/MiniPlayerWindow";
import { NativePlayerApp } from "./components/NativePlayerApp";

const winFlags = window as unknown as {
  __SOURCETIFY_MINI_PLAYER__?: boolean;
  __SOURCETIFY_NATIVE_PLAYER__?: boolean;
};

const isMiniPlayer =
  typeof window !== "undefined" &&
  (Boolean(winFlags.__SOURCETIFY_MINI_PLAYER__) ||
    window.location.hash.startsWith("#/mini-player") ||
    window.location.search.includes("mini-player"));

const isNativePlayer =
  typeof window !== "undefined" &&
  (Boolean(winFlags.__SOURCETIFY_NATIVE_PLAYER__) ||
    window.location.search.includes("native-player"));

const rootEl = document.getElementById("root");
if (rootEl) {
  createRoot(rootEl).render(
    <StrictMode>
      {isMiniPlayer ? (
        <MiniPlayerWindow />
      ) : isNativePlayer ? (
        <NativePlayerApp />
      ) : (
        <App />
      )}
    </StrictMode>,
  );
}
