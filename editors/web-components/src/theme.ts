// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

/**
 * The µcad theme of the page, which can be changed at runtime: the CSS custom properties of
 * `mucad-<name>.css`, e.g. `var(--primary)`, the colors of the code editors and of the viewers.
 */

import "./generated/mucad-dark.css";
import "./generated/mucad-light.css";
import { type Theme, type ThemeName, themes } from "./generated/theme";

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

/** The theme of the page, e.g. its colors. */
export function currentTheme(): Theme {
  return themes[themeName()];
}

/** Change the theme of the page to `name`, e.g. `light`: its CSS, editors and viewers. */
export function setTheme(name: ThemeName) {
  if (name === themeName()) return;
  document.documentElement.setAttribute(ATTRIBUTE, name);
  document.dispatchEvent(new CustomEvent(CHANGE, { detail: name }));
}

/**
 * Call `callback` with the theme and its name after each change of the theme, e.g. to color a
 * scene again. Returns the function, which stops it, e.g. when it is disposed.
 */
export function onThemeChange(callback: (theme: Theme, name: ThemeName) => void) {
  const listener = () => callback(currentTheme(), themeName());
  document.addEventListener(CHANGE, listener);
  return () => document.removeEventListener(CHANGE, listener);
}

/** The choice of the theme by the user: a theme, or `system`, the one of the system. */
export type ThemeChoice = ThemeName | "system";

/** The choices of the theme: the themes and `system`. */
export const THEME_CHOICES = [...Object.keys(themes), "system"] as ThemeChoice[];

/** Whether `choice` is a choice of the theme, e.g. a stored one. */
export function isThemeChoice(choice: string | null | undefined): choice is ThemeChoice {
  return choice === "system" || isThemeName(choice);
}

/** Whether the system prefers a light theme, e.g. in its settings. */
const SYSTEM_LIGHT = window.matchMedia("(prefers-color-scheme: light)");

/** Follows the theme of the system with the choice `system`. */
let followSystem: (() => void) | undefined;

/**
 * Change the theme of the page to the one of `choice`. With `system`, it is the first dark or
 * light theme like the system, and follows the changes of the system.
 */
export function chooseTheme(choice: ThemeChoice) {
  if (followSystem) SYSTEM_LIGHT.removeEventListener("change", followSystem);
  followSystem = undefined;
  if (choice !== "system") return setTheme(choice);
  followSystem = () => {
    const dark = !SYSTEM_LIGHT.matches;
    const name = (Object.keys(themes) as ThemeName[]).find((name) => themes[name].dark === dark);
    setTheme(name ?? DEFAULT_THEME);
  };
  SYSTEM_LIGHT.addEventListener("change", followSystem);
  followSystem();
}
