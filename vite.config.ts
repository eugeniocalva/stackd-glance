import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

export default defineConfig({
  plugins: [react()],
  clearScreen: false,
  server: { port: 1430, strictPort: true, watch: { ignored: ["**/src-tauri/**", "**/probe/**"] } },
  // Both systems bring a current browser engine: WebView2 and the one of macOS 14.
  // No files inside other files: the security rule in tauri.conf.json refuses them.
  build: { target: ["chrome120", "safari17"], assetsInlineLimit: 0 },
});
