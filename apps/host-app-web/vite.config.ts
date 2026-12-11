import { defineConfig } from "vite";

// The web host app. Each package of `js/packages/` it imports opens its own `.wasm`
// with `new URL(…, import.meta.url)` and top-level `await`; Vite serves and
// emits the file from that, and the `es2022` target keeps the `await`.
export default defineConfig({
  build: { target: "es2022" },
  server: { port: 5181, strictPort: true },
  preview: { port: 5181, strictPort: true },
});
