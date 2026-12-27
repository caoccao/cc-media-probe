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

// The check of the specification map (plan section 5.5): every cell that names something a code span, or a list of
// them, and every row of specifications at least one module; every module of the library's areas on a row, and every row a module; every specification a document of the
// manifests; section 3 the inverse of section 2; and section 4 the rows of the manifest that G1.5 approved.

import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { TEXT_ENCODING } from '../../constants.ts';
import { knownDocuments } from '../deliverables/check.ts';
import { MANIFEST_FILE, SPECIFICATIONS_DIRECTORY } from '../documents/constants.ts';
import { readDocuments } from '../documents/manifest.ts';
import {
  AREAS,
  EXCEPTION_GATE,
  LIBRARY_SOURCE,
  MAP_FILE,
  MODULE_ROOT,
  NAME_SEPARATOR,
  PAIR_SEPARATOR,
  RUST_EXTENSION,
  TESTS_DIRECTORY,
  TESTS_FILE,
} from './constants.ts';
import { type SpecificationMap, readSpecificationMap } from './map.ts';
import {
  DUPLICATE_ROW,
  MISSING_EXCEPTION,
  MISSING_FROM_MODULES,
  MISSING_FROM_SPECIFICATIONS,
  MISSING_MAP,
  MISSING_MODULE,
  NO_FOLLOWING_MODULE,
  NO_MODULE,
  NOT_AN_EXCEPTION,
  NOT_A_LIST,
  NOT_ONE_NAME,
  UNKNOWN_SPECIFICATION,
} from './messages.ts';

/** The findings of the specification map in `root`, whose files Git lists as `files`. A missing manifest of the
 * documents, which the check of the documents names, leaves section 4 uncompared. */
export function checkSpecificationMap(root: string, files: readonly string[]): string[] {
  const file = join(...MAP_FILE);
  if (!existsSync(join(root, file))) {
    return [`${file}: ${MISSING_MAP}`];
  }
  const map = readSpecificationMap(readFileSync(join(root, file), TEXT_ENCODING));
  const approved = approvedExceptions(root);
  return [
    ...map.unnamed.map((cell) => `${file}: ${cell}: ${NOT_ONE_NAME}`),
    ...map.unlisted.map((cell) => `${file}: ${cell}: ${NOT_A_LIST}`),
    ...map.unfollowed.map((name) => `${file}: ${name}: ${NO_FOLLOWING_MODULE}`),
    ...map.duplicates.map((name) => `${file}: ${name}: ${DUPLICATE_ROW}`),
    ...compareModules(file, [...map.modules.keys()], libraryModules(files)),
    ...checkDocuments(file, map, new Set(knownDocuments(root).keys())),
    ...compareSections(file, map),
    ...(approved === undefined ? [] : compareExceptions(file, map.exceptions, approved)),
  ];
}

/** The rows of the manifest of the documents in `root` that G1.5 approved, none where the manifest is missing. */
function approvedExceptions(root: string): string[] | undefined {
  const manifest = join(...SPECIFICATIONS_DIRECTORY, MANIFEST_FILE);
  if (!existsSync(join(root, manifest))) {
    return undefined;
  }
  const entries = readDocuments(manifest, readFileSync(join(root, manifest), TEXT_ENCODING)).entries;
  return entries.filter((entry) => entry.approved === EXCEPTION_GATE).map((entry) => entry.identifier);
}

/** The modules of the library's areas among `files`, named below its source folder: every Rust file but the module
 * roots, which only declare (R30), and the tests. */
export function libraryModules(files: readonly string[]): string[] {
  return files
    .filter((name) => name.startsWith(LIBRARY_SOURCE) && name.endsWith(RUST_EXTENSION))
    .map((name) => name.slice(LIBRARY_SOURCE.length))
    .filter((name) => AREAS.some((area) => name.startsWith(area)))
    .filter((name) => {
      const components = name.split(NAME_SEPARATOR);
      const last = components[components.length - 1];
      return last !== MODULE_ROOT && last !== TESTS_FILE && !components.includes(TESTS_DIRECTORY);
    });
}

/** Every module of `present` on a row of `mapped`, and every row a module of `present`. */
export function compareModules(file: string, mapped: readonly string[], present: readonly string[]): string[] {
  return bothWays(file, present, mapped, MISSING_MODULE, NO_MODULE);
}

/** Every specification that `map` names is one of `documents`. */
export function checkDocuments(file: string, map: SpecificationMap, documents: ReadonlySet<string>): string[] {
  const named = new Set([
    ...[...map.modules.values()].flat(),
    ...map.specifications.keys(),
    ...map.exceptions,
  ]);
  return [...named].filter((name) => !documents.has(name)).map((name) => `${file}: ${UNKNOWN_SPECIFICATION} ${name}`);
}

/** Section 3 pairs each specification with exactly the modules that section 2 pairs with it. */
export function compareSections(file: string, map: SpecificationMap): string[] {
  const byModule = pairs(map.modules, (module, specification) => [specification, module]);
  const bySpecification = pairs(map.specifications, (specification, module) => [specification, module]);
  return bothWays(file, [...byModule], [...bySpecification], MISSING_FROM_SPECIFICATIONS, MISSING_FROM_MODULES);
}

/** The pairs of `rows`, each a specification and a module that `order` takes from a row's key and one of its values. */
function pairs(
  rows: ReadonlyMap<string, readonly string[]>,
  order: (key: string, value: string) => [string, string],
): Set<string> {
  return new Set([...rows].flatMap(([key, values]) => values.map((value) => order(key, value).join(PAIR_SEPARATOR))));
}

/** Section 4 lists exactly the rows of the manifest that G1.5 approved, `approved`. */
export function compareExceptions(file: string, listed: readonly string[], approved: readonly string[]): string[] {
  return bothWays(file, approved, listed, MISSING_EXCEPTION, NOT_AN_EXCEPTION);
}

/** Each name of `expected` that `found` lacks, with `missing`, and each of `found` that `expected` lacks, with
 * `unexpected`. */
function bothWays(
  file: string,
  expected: readonly string[],
  found: readonly string[],
  missing: string,
  unexpected: string,
): string[] {
  const expectedNames = new Set(expected);
  const foundNames = new Set(found);
  return [
    ...expected.filter((name) => !foundNames.has(name)).map((name) => `${file}: ${name}: ${missing}`),
    ...found.filter((name) => !expectedNames.has(name)).map((name) => `${file}: ${name}: ${unexpected}`),
  ];
}
