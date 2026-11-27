import { defineConfig } from "vite";
import react from "@vitejs/plugin-react";

// https://vitejs.dev/config/
export default defineConfig(async () => ({
  plugins: [react()],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
    proxy: {
      '/api': {
        target: 'http://8.154.33.65:25599',
        changeOrigin: true,
      },
      '/ws': {
        target: 'ws://8.154.33.65:25599',
        changeOrigin: true,
        ws: true,
      },
    },
  },
}));
