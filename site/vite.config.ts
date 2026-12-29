import { copyFileSync, existsSync, readFileSync, writeFileSync } from "node:fs";
import { resolve } from "node:path";
import react from "@vitejs/plugin-react";
import { defineConfig, type Plugin } from "vite";

// `Host` must stay that of the page: the server refuses writes whose `Origin`
// does not match it.
const proxy = { "/api": { target: "http://127.0.0.1:4800", changeOrigin: false } };

// The policy the server sends: the preview, where the browser tests run, sends it
// too, so that a breach shows up before publishing.
const csp =
  "default-src 'self'; img-src 'self' data:; object-src 'none'; base-uri 'none'; form-action 'self'; frame-ancestors 'none'; style-src-attr 'unsafe-inline'";

/** What the demonstration on GitHub Pages needs besides the normal build. */
function demoPages(): Plugin {
  const wiki = new URL("./demo/wiki.json", import.meta.url);
  let out = "";
  return {
    name: "demo-pages",
    configResolved(config) {
      out = resolve(config.root, config.build.outDir);
    },
    buildStart() {
      if (!existsSync(wiki)) {
        this.error(
          "Manca site/demo/wiki.json. Con drago-web avviato, da site/: " +
            "mkdir -p demo && curl -f -o demo/wiki.json http://127.0.0.1:4800/api/v1/wiki",
        );
      }
      this.emitFile({ type: "asset", fileName: "wiki.json", source: readFileSync(wiki) });
    },
    writeBundle() {
      // Pages has no fallback: an address inside the site is answered by 404.html.
      copyFileSync(resolve(out, "index.html"), resolve(out, "404.html"));
      writeFileSync(resolve(out, ".nojekyll"), "");
    },
  };
}

export default defineConfig(({ mode }) => {
  const demo = mode === "demo";
  return {
    plugins: [react(), demo && demoPages()],
    base: demo ? "/drago/" : "/",
    // The server keeps /app/, whose names change with their content, for ever, and
    // /assets/, the art with fixed names, for an hour. An inlined font would be a
    // `data:` address, which the policy refuses.
    build: { outDir: demo ? "dist-demo" : "dist", assetsDir: "app", assetsInlineLimit: 0 },
    server: { proxy },
    preview: { proxy, headers: { "Content-Security-Policy": csp } },
    test: { include: ["src/**/*.test.ts"] },
  };
});
