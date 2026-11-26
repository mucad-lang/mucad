// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import { startDesktopApp } from "./app";
import "./style.css";

const app = await startDesktopApp(document.body);

// The shortcuts of the file actions (Cmd on macOS).
document.addEventListener("keydown", (event) => {
  if (!event.ctrlKey && !event.metaKey) return;
  const action = {
    n: app.newFile,
    o: app.open,
    s: event.shiftKey ? app.saveAs : app.save,
    e: app.exportModel,
  }[event.key.toLowerCase()];
  if (!action) return;
  event.preventDefault();
  void action();
});
