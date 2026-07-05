import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// ponytail: no Tauri host/port guard yet; add `clearScreen:false` + server config when wiring tauri dev
export default defineConfig({
  plugins: [react()],
  build: {
    target: "esnext",
  },
  clearScreen: false,
});