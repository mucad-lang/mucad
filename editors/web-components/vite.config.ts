// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import { defineConfig, type Plugin } from "vite";

/** The sources of the standalone bundles of `<mucad-viewer>` and `<mucad-codesnippet>`. */
const BUNDLES: Record<string, string> = {
  "mucad-viewer": "/src/elements/mucad-viewer.ts",
  "mucad-codesnippet": "/src/elements/mucad-codesnippet.ts",
};

/** The source of the style of the mdBooks, see `src/docs/book.css`. */
const BOOK_STYLE = "/src/docs/book.css";

/**
 * The demo page `public/demo.html` loads the bundles, e.g. `mucad-viewer.js`, like a page of
 * the documentation, the development server serves their sources instead.
 */
function serveBundleSources(): Plugin {
  return {
    name: "mucad-bundle-sources",
    configureServer(server) {
      // The request is a Node.js request, whose types are not installed.
      server.middlewares.use((request: { url?: string }, _response, next) => {
        const name = request.url?.match(/^\/([\w-]+)\.js$/)?.[1];
        if (name && name in BUNDLES) request.url = BUNDLES[name];
        next();
      });
    },
  };
}

/**
 * Load the CSS of each bundle, e.g. of the Monaco editor, by the bundle itself, which Vite
 * leaves to the page otherwise, so a page only needs the script of a bundle.
 */
function loadBundleCss(): Plugin {
  return {
    name: "mucad-bundle-css",
    apply: "build",
    // The CSS of the chunks is known, when the bundle is generated.
    generateBundle(_options, bundle) {
      for (const chunk of Object.values(bundle)) {
        if (chunk.type !== "chunk" || !chunk.isEntry) continue;
        const links = [...(chunk.viteMetadata?.importedCss ?? [])].map(
          (file) =>
            `document.head.append(Object.assign(document.createElement("link"), ` +
            `{ rel: "stylesheet", href: new URL(${JSON.stringify(`./${file}`)}, import.meta.url).href }));\n`,
        );
        chunk.code = links.join("") + chunk.code;
      }
    },
  };
}

/**
 * The standalone bundles of `<mucad-viewer>` and `<mucad-codesnippet>`, e.g. for the
 * documentation: `dist/mucad-viewer.js` and `dist/mucad-codesnippet.js` with three.js and the
 * compiler, whose WebAssembly binary in `dist/assets` is loaded relative to the bundles.
 *
 * The mode `docs` only builds the bundle of `<mucad-codesnippet>` and the style of the books
 * `mucad-book.css` without the demo pages, into the `--outDir` of a book, see `npm run docs`.
 */
export default defineConfig(({ mode }) => {
  const docs = mode === "docs";
  const bundles = docs
    ? { "mucad-codesnippet": BUNDLES["mucad-codesnippet"], "mucad-book": BOOK_STYLE }
    : BUNDLES;
  return {
    // Relative paths, so the bundle can be served from any directory.
    base: "./",
    publicDir: docs ? false : "public",
    plugins: [serveBundleSources(), loadBundleCss()],
    server: {
      open: "/demo.html",
      // The npm workspace and the WebAssembly package, which is outside of it.
      fs: { allow: ["..", "../../crates/wasm/pkg"] },
    },
    preview: { open: "/demo.html" },
    build: {
      // The bundles are modules with three.js, which alone is about 500 kB, and the code
      // snippet with the Monaco editor, which is about 3 MB.
      chunkSizeWarningLimit: 3500,
      rolldownOptions: {
        input: Object.fromEntries(
          Object.entries(bundles).map(([name, source]) => [name, source.slice(1)]),
        ),
        // The bundles export the element classes, e.g. to set the compiler of a viewer.
        preserveEntrySignatures: "exports-only",
        output: {
          entryFileNames: "[name].js",
          // The style of the books has a fixed name, which the books load.
          assetFileNames: (asset) =>
            asset.names.includes("mucad-book.css")
              ? "[name][extname]"
              : "assets/[name]-[hash][extname]",
        },
      },
    },
    // The WebAssembly package loads its binary relative to its JavaScript module.
    optimizeDeps: { exclude: ["mucad-wasm"] },
  };
});
