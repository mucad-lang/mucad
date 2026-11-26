# µcad desktop app

Edit, display and export a µcad file in a native window: the code editor and the viewer of the
[web components](../web-components) in a [Tauri](https://tauri.app/) app.

- One µcad file at a time: new, open, save, save as and export of its model
- It starts with a random example of the repository as template of a new file
- The code is compiled after each change, its model and diagnostics are shown beside it
- The window title shows the name of the file, `●` marks unsaved changes, which are not lost
  without asking, e.g. by opening another file or closing the app
- Native dialogs to open and save files and to export models

| Shortcut | Action |
|---|---|
| Ctrl+N | New file |
| Ctrl+O | Open a file |
| Ctrl+S | Save |
| Ctrl+Shift+S | Save as |
| Ctrl+E | Export the model |
| Ctrl+Enter | Compile |

On macOS, the shortcuts use Cmd instead of Ctrl.

## Build

Requirements: [Rust](https://rustup.rs/) with the target `wasm32-unknown-unknown`,
[`wasm-pack`](https://rustwasm.github.io/wasm-pack/), [Node.js](https://nodejs.org/) and the
[system dependencies of Tauri](https://tauri.app/start/prerequisites/), on Debian and Ubuntu:

```sh
sudo apt install libwebkit2gtk-4.1-dev build-essential curl wget file libxdo-dev libssl-dev \
  libayatana-appindicator3-dev librsvg2-dev libjavascriptcoregtk-4.1-dev
```

```sh
cd editors
npm run wasm                     # Build the WebAssembly package into crates/wasm/pkg
npm install
npm run tauri -w mucad-desktop dev     # Start the app with the dev server
npm run tauri -w mucad-desktop build   # Build the app and its installers
```

The Rust crate `src-tauri` is a member of the Cargo workspace, but not a default member, so
`cargo build` in the repository does not need the system dependencies of Tauri.
After changes in the Rust code of the compiler, run `npm run wasm` again.
