// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The µcad theme of the page, which can be changed at runtime: the CSS custom properties of
 * `mucad-<name>.css`, e.g. `var(--primary)`, the colors of the code editors and of the viewers.
 */

import "./generated/mucad-dark.css";
import "./generated/mucad-light.css";
import { type ThemeColors, type ThemeName, themes } from "./generated/theme";

/** The attribute of `<html>` with the name of the theme, the default one without it. */
const ATTRIBUTE = "data-mucad-theme";

/** The event of the document after the theme changed, with its name. */
const CHANGE = "mucad-theme-change";

/** The default theme, the first one of `themes`. */
export const DEFAULT_THEME = Object.keys(themes)[0] as ThemeName;

/** Whether `name` is the name of a theme, e.g. a stored one. */
export function isThemeName(name: string | null | undefined): name is ThemeName {
  return !!name && Object.hasOwn(themes, name);
}

/** The name of the theme of the page. */
export function themeName(): ThemeName {
  const name = document.documentElement.getAttribute(ATTRIBUTE);
  return isThemeName(name) ? name : DEFAULT_THEME;
}

/** The colors of the theme of the page. */
export function themeColors(): ThemeColors {
  return themes[themeName()];
}

/** Change the theme of the page to `name`, e.g. `light`: its CSS, editors and viewers. */
export function setTheme(name: ThemeName) {
  if (name === themeName()) return;
  document.documentElement.setAttribute(ATTRIBUTE, name);
  document.dispatchEvent(new CustomEvent(CHANGE, { detail: name }));
}

/**
 * Call `callback` with the colors and the name of the theme after each change of the theme,
 * e.g. to color a scene again. Returns the function, which stops it, e.g. when it is disposed.
 */
export function onThemeChange(callback: (colors: ThemeColors, name: ThemeName) => void) {
  const listener = () => callback(themeColors(), themeName());
  document.addEventListener(CHANGE, listener);
  return () => document.removeEventListener(CHANGE, listener);
}
