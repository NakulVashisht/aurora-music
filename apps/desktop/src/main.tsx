import { render } from "solid-js/web";
import { getCurrentWindow } from "@tauri-apps/api/window";
import App from "./App";
import OrbOverlay from "./orb";
import "./styles/theme.css";

const label = getCurrentWindow().label;

const root = document.getElementById("root");
if (label === "orb") {
  render(() => <OrbOverlay />, root!);
} else {
  render(() => <App />, root!);
}
