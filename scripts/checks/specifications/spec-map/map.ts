/*
* Copyright (c) 2026-2027. caoccao.com Sam Cao
* All rights reserved.

* Licensed under the Apache License, Version 2.0 (the "License");
* you may not use this file except in compliance with the License.
* You may obtain a copy of the License at

* http://www.apache.org/licenses/LICENSE-2.0

* Unless required by applicable law or agreed to in writing, software
* distributed under the License is distributed on an "AS IS" BASIS,
* WITHOUT WARRANTIES OR CONDITIONS OF ANY KIND, either express or implied.
* See the License for the specific language governing permissions and
* limitations under the License.
*/

// The tables of the specification map (plan section 5.5, `docs/guide/spec-map.md`): each module with the specifications
// that it follows, each specification with its modules, and the source exceptions of G1.5.

import { EMPTY, ROW_END } from '../constants.ts';
import { section, tableRows } from '../deliverables/plan-tables.ts';
import {
  CODE_GROUP,
  CODE_SPAN_PATTERN,
  EXCEPTIONS_HEADER,
  EXCEPTIONS_HEADING,
  MODULES_HEADER,
  LIST_SEPARATOR,
  MODULES_HEADING,
  NONE_PATTERN,
  ONE_CODE_SPAN_PATTERN,
  SECTION_START,
  SPECIFICATIONS_HEADER,
  SPECIFICATIONS_HEADING,
} from './constants.ts';

/** What the map says. */
export interface SpecificationMap {
  /** Each module, with the specifications that it follows, none for one that follows none. */
  readonly modules: ReadonlyMap<string, readonly string[]>;
  /** Each specification, with the modules that follow it. */
  readonly specifications: ReadonlyMap<string, readonly string[]>;
  /** The sources that section 4 lists. */
  readonly exceptions: readonly string[];
  /** The modules and specifications that two rows name. */
  readonly duplicates: readonly string[];
  /** The cells that should name one module, specification or source, and hold something else. */
  readonly unnamed: readonly string[];
  /** The cells that should list specifications or modules, and hold something else. */
  readonly unlisted: readonly string[];
  /** The specifications whose row lists no module, which leaves them out of the comparison of the two sections. */
  readonly unfollowed: readonly string[];
}

/** What the rows of the map get wrong: the names that two rows give, and the cells that do not parse. */
interface Faults {
  readonly duplicates: string[];
  readonly unnamed: string[];
  readonly unlisted: string[];
}

/** The map that `text` holds. */
export function readSpecificationMap(text: string): SpecificationMap {
  const lines = text.split(ROW_END);
  const faults: Faults = { duplicates: [], unnamed: [], unlisted: [] };
  const modules = keyed(section(lines, MODULES_HEADING, SPECIFICATIONS_HEADING), MODULES_HEADER, faults);
  const listed = section(lines, SPECIFICATIONS_HEADING, EXCEPTIONS_HEADING);
  const specifications = keyed(listed, SPECIFICATIONS_HEADER, faults);
  const unfollowed = [...specifications].filter(([, followers]) => followers.length === 0).map(([name]) => name);
  const exceptions = tableRows(section(lines, EXCEPTIONS_HEADING, SECTION_START), EXCEPTIONS_HEADER).map(
    ([source = EMPTY]) => named(source, faults),
  );
  return { modules, specifications, exceptions, ...faults, unfollowed };
}

/** The rows of the tables of `lines` whose header row is `header`, each by the name of its first cell, with the names
 * that its second lists; each name that two rows give joins the `faults`, as each cell that does not parse does. */
function keyed(lines: readonly string[], header: string, faults: Faults): Map<string, string[]> {
  const rows = new Map<string, string[]>();
  for (const [key = EMPTY, values = EMPTY] of tableRows(lines, header)) {
    const name = named(key, faults);
    if (rows.has(name)) {
      faults.duplicates.push(name);
    }
    rows.set(name, listing(values, faults));
  }
  return rows;
}

/** The name in `cell`, which is one code span: a cell that is not joins the `faults`, and gives its first code span,
 * or its text where it holds none. */
function named(cell: string, faults: Faults): string {
  if (!ONE_CODE_SPAN_PATTERN.test(cell)) {
    faults.unnamed.push(cell);
  }
  return codeSpans(cell)[0] ?? cell;
}

/** The names that `cell` lists: none for "None", alone or with what the module is, and otherwise its code spans,
 * separated by commas. A row of specifications that lists none is named apart (`unfollowed`), since only a module
 * follows no specification. A cell that is neither joins the `faults`, and gives the code spans that it holds, so that
 * text beside them, such as a source's name without its code span, is never passed over in silence. */
function listing(cell: string, faults: Faults): string[] {
  if (NONE_PATTERN.test(cell)) {
    return [];
  }
  if (!cell.split(LIST_SEPARATOR).every((item) => ONE_CODE_SPAN_PATTERN.test(item))) {
    faults.unlisted.push(cell);
  }
  return codeSpans(cell);
}

/** The text of each code span of `cell`. */
function codeSpans(cell: string): string[] {
  return [...cell.matchAll(CODE_SPAN_PATTERN)].map((match) => match[CODE_GROUP] ?? EMPTY);
}
