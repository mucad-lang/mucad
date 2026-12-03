// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * µcad web components, which the web viewer and the desktop app are made of: the app, the
 * custom elements `<mucad-button>`, `<mucad-navbar>`, `<mucad-editor>` with its
 * `<mucad-search-bar>`, `<mucad-diagnostics>`, `<mucad-console>`, `<mucad-codesnippet>`,
 * `<mucad-export-button>`, `<mucad-share-menu>` with its `<mucad-qr-code>`, `<mucad-viewer>` with
 * its `<mucad-viewer-overlay>` and `<mucad-info-widget>`, the dock, the camera controls, the
 * compiler, the search in the code, the services of documents and shared links, the examples and
 * the platform.
 */

import "./generated/theme.css";
import "./style.css";

export * from "./app/app";
export * from "./camera-controls";
export * from "./compiler/types";
export { wasmCompiler } from "./compiler/wasm";
export * from "./dock";
export * from "./editor";
export * from "./examples";
export { MucadCodeSnippet } from "./elements/mucad-codesnippet";
export { MucadButton } from "./elements/mucad-button";
export { MucadConsole } from "./elements/mucad-console";
export { MucadDiagnostics } from "./elements/mucad-diagnostics";
export { MucadEditor } from "./elements/mucad-editor";
export { MucadExportButton, exportFormat } from "./elements/mucad-export-button";
export { MucadNavbar } from "./elements/mucad-navbar";
export { MucadSearchBar } from "./elements/mucad-search-bar";
export { MucadQrCode, drawQrCode } from "./elements/mucad-qr-code";
export { MucadShareMenu } from "./elements/mucad-share-menu";
export { MucadInfoWidget, markdownTable } from "./elements/mucad-info-widget";
export { MucadViewer } from "./elements/mucad-viewer";
export { CORNERS, type Corner, MucadViewerOverlay } from "./elements/mucad-viewer-overlay";
export * from "./platform";
export * from "./search";
export * from "./services/documents";
export * as share from "./services/share";
export * from "./generated/theme";
export * from "./grid";
export * from "./model-material";
export * from "./viewer";
