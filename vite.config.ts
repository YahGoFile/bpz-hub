/// <reference types="vitest/config" />
import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";
import tailwindcss from "@tailwindcss/vite";

// Tauri expects a fixed dev port and doesn't want the screen cleared.
// Release builds: minified names, no source maps, no console logs or comments left in.
export default defineConfig(({ mode }) => ({
  plugins: [react(), tailwindcss()],
  clearScreen: false,
  server: { port: 1420, strictPort: true },
  esbuild: mode === "production" ? { drop: ["console", "debugger"], legalComments: "none" } : {},
  build: { target: "es2022", chunkSizeWarningLimit: 800, sourcemap: false, minify: "esbuild" },
  test: {
    environment: "jsdom",
    include: ["src/**/*.test.{ts,tsx}"],
  },
}));
