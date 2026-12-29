import react from "@vitejs/plugin-react";
import { defineConfig } from "vite";

// `Host` must stay that of the page: the server refuses writes whose `Origin`
// does not match it.
const proxy = { "/api": { target: "http://127.0.0.1:4800", changeOrigin: false } };

// The policy the server sends: the preview, where the browser tests run, sends it
// too, so that a breach shows up before publishing.
const csp =
  "default-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'; style-src-attr 'unsafe-inline'";

export default defineConfig({
  plugins: [react()],
  // The server keeps /app/, whose names change with their content, for ever, and
  // /assets/, the art with fixed names, for an hour. An inlined font would be a
  // `data:` address, which the policy refuses.
  build: { assetsDir: "app", assetsInlineLimit: 0 },
  server: { proxy },
  preview: { proxy, headers: { "Content-Security-Policy": csp } },
  test: { include: ["src/**/*.test.ts"] },
});
