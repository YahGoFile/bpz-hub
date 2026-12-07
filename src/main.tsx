import { StrictMode } from "react";
import { createRoot } from "react-dom/client";
import "./styles/index.css";
import { App } from "./App";
import { Overlay } from "./app/Overlay";

const root = document.getElementById("root");
if (root) {
  // The same page runs in the overlay window (index.html#overlay).
  const overlay = window.location.hash === "#overlay";
  createRoot(root).render(<StrictMode>{overlay ? <Overlay /> : <App />}</StrictMode>);
}
