import { defineConfig } from "vite";
import { svelte } from "@sveltejs/vite-plugin-svelte";
import tailwindcss from "@tailwindcss/vite";

const host = process.env.TAURI_DEV_HOST;

export default defineConfig(({ command }) => ({
  // A cold virtual CSS request can fall back to the raw .svelte file in Vite dev.
  plugins: [tailwindcss(), svelte({ emitCss: command === "build" })],
  clearScreen: false,
  server: {
    port: 1420,
    strictPort: true,
    host: host || false,
    hmr: host
      ? {
          protocol: "ws",
          host,
          port: 1421,
        }
      : undefined,
    watch: {
      ignored: ["**/src-tauri/**"],
    },
  },
  esbuild: {
    legalComments: "none",
  },
  build: {
    target: "esnext",
    rollupOptions: {
      output: {
        manualChunks(id) {
          if (id.includes("@tauri-apps/api/")) return "vendor-tauri";
          if (id.includes("node_modules/svelte/")) return "vendor-svelte";
          if (id.includes("node_modules/lucide-svelte/")) return "vendor-icons";
          if (id.includes("/src/lib/i18n/en.json")) return "i18n-en";
          if (id.includes("/src/lib/i18n/es.json")) return "i18n-es";
        },
      },
    },
  },
}));
