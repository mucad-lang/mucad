// Copyright © 2026 The µcad authors <info@mucad.org>
// SPDX-License-Identifier: AGPL-3.0-or-later

import type { Compiler, Preamble } from "../compiler/types";

/** The code and the name of the document of a shared link. */
export interface SharedLink {
  code: string;
  name?: string;
}

/**
 * The link data in `url`: in its fragment, e.g. `#wrUBQUQABENpcmNsZShyID0gMTBtbSk7CgM`, or as
 * query parameter `?code=`, `undefined` without one.
 */
export function linkInUrl(url: URL): string | undefined {
  if (url.hash.length > 1) return url.hash;
  if (url.searchParams.has("code")) return url.search;
  return undefined;
}

/** The preamble of a shared link with the name of its document. */
export function preamble(name?: string): Preamble {
  return name === undefined ? {} : { name };
}

/** The code and the name in the preamble of a shared link. */
export async function decodeLink(compiler: Compiler, link: string): Promise<SharedLink> {
  const { code, preamble } = await compiler.decodeLink(link);
  const { name } = preamble;
  return { code, name: typeof name === "string" ? name : undefined };
}
