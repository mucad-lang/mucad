# µcad desktop app

Edit, display and export a µcad file in a native window: the code editor and the viewer of the
[web components](../web-components) in a [Tauri](https://tauri.app/) app.

- One µcad file per window: new, open, save, save as and export of its model. New Window opens
  another window with a new file, which is a process of its own, Quit closes only its window
- Format on Save, which is on by default, formats the code before it is saved
- A search bar above the code, Ctrl+F opens and closes it, Ctrl+H with replacing: Enter and
  Shift+Enter go to the next and previous match, Alt+C, Alt+W and Alt+R switch matching the case,
  whole words and regular expressions
- It starts with the most recent file, which is opened or saved, without one with a new file
  `Untitled.mu`, whose code is a random example of the repository
- The code is compiled after each change, its model is shown beside it, its diagnostics and
  printed lines below it, while there are any
- The window title shows the name of the file, `●` marks unsaved changes, which are not lost
  without asking, e.g. by opening another file or closing the app
- A dark and a light theme, or the one of the system, which is stored, dark by default
- Zoom of the UI, which is stored: in with Ctrl++, out with Ctrl+-, back with Ctrl+0. In the
  focused viewer, Ctrl++ and Ctrl+- zoom its camera instead
- A µcad file dropped on the window is opened
- Native dialogs to open and save files and to export models, links of Help in the browser

The standard menu:

| Menu | Items |
|---|---|
| File | New (Ctrl+N), New Window (Ctrl+Shift+N), Open… (Ctrl+O), Save (Ctrl+S), Save As… (Ctrl+Shift+S), Export… (Ctrl+E), Quit (Ctrl+Q) |
| Edit | Undo (Ctrl+Z), Redo (Ctrl+Shift+Z), Cut, Copy, Paste, Select All, Find (Ctrl+F), Replace (Ctrl+H), Format (Ctrl+Shift+F), Format on Save |
| Design | Compile (F5, also Ctrl+Enter in the code) |
| View | Zoom UI In (Ctrl++), Zoom UI Out (Ctrl+-), Reset UI Zoom (Ctrl+0), Theme (Dark, Light, System), Reset Camera |
| Help | Documentation, Report a Bug, About µcad |

On macOS, the shortcuts use Cmd instead of Ctrl, Replace is Cmd+Alt+F, About and Quit are in
the menu of the app.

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
