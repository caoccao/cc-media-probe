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

// One run of the language tables' generator: read the stored ISO 639-2 code list and the stored IANA Language Subtag
// Registry that the manifest names, check each checksum against the manifest's, and write the tables' files (plan
// Phase 3, task 10). A manifest with any finding, or with more than one row for a source, writes nothing, as the
// review of that task asked, which found a repeated row written from; so does a source that gives no entry of a
// table, and the four files are replaced as one, as its second review asked. Its third review found an empty second
// file of the code table written, and a missing manifest or an unreadable source thrown rather than reported: each
// file of the table must hold an entry, and a file that cannot be read is a problem with its path, which gives the
// status 1. A run holds the lock of `LOCK_DIRECTORY` from start to end (`replace.ts`): as the fourth review asked,
// which found a run with a missing manifest leaving an interrupted run's mixed tables as they were, it undoes such a run
// before it reads the manifest and the sources.

import { existsSync, readFileSync } from 'node:fs';
import { join } from 'node:path';

import { TEXT_ENCODING } from '../../constants.ts';
import { FILES_DIRECTORY, MANIFEST_FILE, SPECIFICATIONS_DIRECTORY } from '../documents/constants.ts';
import { type DocumentEntry, readDocuments, storedPath } from '../documents/manifest.ts';
import { checksum } from '../downloads.ts';
import {
  CHANGED_SOURCE,
  CODE_LIST_IDENTIFIER,
  EMPTY_FIRST_CODES,
  EMPTY_REGISTRY,
  EMPTY_SECOND_CODES,
  EMPTY_TERMINOLOGY,
  LOCK_DIRECTORY,
  MISSING_SOURCE,
  REGION_DIRECTORY,
  REGION_FILE,
  REGISTRY_IDENTIFIER,
  REPEATED_SOURCE,
  TABLE_DIRECTORY,
  TABLE_FILES,
  TERMINOLOGY_FILE,
  UNLISTED_SOURCE,
  UNREADABLE_FILE,
  WRITTEN_TABLE,
} from './constants.ts';
import type { Replacement } from './journal.ts';
import { tableEntries } from './parse.ts';
import { regionSubtags } from './registry.ts';
import { type RenderedFile, renderPacked, renderTable, type TableSource, tablePartitions } from './render.ts';
import { replaceTables } from './replace.ts';

/** A stored source: its text, and its identifier, edition and checksum in the manifest. */
interface StoredSource {
  readonly file: string;
  readonly text: string;
  readonly source: TableSource;
}

/** The tables that the generator writes, by component, relative to the repository root. */
export function tablePaths(): string[][] {
  return [
    ...TABLE_FILES.map(({ fileName }) => [...TABLE_DIRECTORY, fileName]),
    [...TABLE_DIRECTORY, TERMINOLOGY_FILE.fileName],
    [...REGION_DIRECTORY, REGION_FILE.fileName],
  ];
}

/** Writes the language tables of the repository at `root`; returns the exit status: 0, or 1 after any problem. */
export function generateLanguageTable(root: string): number {
  const problems: string[] = [];
  const tables = tablePaths();
  if (replaceTables(root, tables, join(root, ...LOCK_DIRECTORY), () => renderedTables(root, problems), problems)) {
    console.log(WRITTEN_TABLE, ...tables.map((table) => join(...table)));
  }
  problems.forEach((problem) => console.error(problem));
  return problems.length > 0 ? 1 : 0;
}

/** The tables rendered from the manifest and the sources of the repository at `root`, or `undefined` after adding
 * each problem that refuses them to `problems`. */
function renderedTables(root: string, problems: string[]): Replacement[] | undefined {
  const manifestFile = join(...SPECIFICATIONS_DIRECTORY, MANIFEST_FILE);
  const manifestBytes = readBytes(root, manifestFile, problems);
  if (manifestBytes === undefined) {
    return undefined;
  }
  const manifest = readDocuments(manifestFile, manifestBytes.toString(TEXT_ENCODING));
  if (manifest.findings.length > 0) {
    problems.push(...manifest.findings);
    return undefined;
  }
  const codeList = storedSource(root, manifest.entries, CODE_LIST_IDENTIFIER, problems);
  const registry = storedSource(root, manifest.entries, REGISTRY_IDENTIFIER, problems);
  if (codeList === undefined || registry === undefined) {
    return undefined;
  }
  const codes = tableEntries(codeList.file, codeList.text);
  const regions = regionSubtags(registry.file, registry.text);
  const [firstCodes, secondCodes] = tablePartitions(codes.entries);
  const tables: [string, number, string][] = [
    [codeList.file, firstCodes.length, EMPTY_FIRST_CODES],
    [codeList.file, secondCodes.length, EMPTY_SECOND_CODES],
    [codeList.file, codes.terminology.length, EMPTY_TERMINOLOGY],
    [registry.file, regions.subtags.length, EMPTY_REGISTRY],
  ];
  const empty = tables.filter(([, count]) => count === 0).map(([file, , message]) => `${file}: ${message}`);
  if (codes.findings.length > 0 || regions.findings.length > 0 || empty.length > 0) {
    problems.push(...codes.findings, ...regions.findings, ...empty);
    return undefined;
  }
  const files: [string[], RenderedFile][] = [
    ...renderTable(codes.entries, codeList.source).map((file): [string[], RenderedFile] => [TABLE_DIRECTORY, file]),
    [TABLE_DIRECTORY, renderPacked(TERMINOLOGY_FILE, codes.terminology, codeList.source)],
    [REGION_DIRECTORY, renderPacked(REGION_FILE, regions.subtags, registry.source)],
  ];
  return files.map(([directory, { fileName, text }]) => ({ table: [...directory, fileName], text }));
}

/** The source `identifier` of `entries`, stored in `root` with the manifest's checksum, or `undefined` after adding
 * the problem that keeps it from being read to `problems`. */
function storedSource(
  root: string,
  entries: readonly DocumentEntry[],
  identifier: string,
  problems: string[],
): StoredSource | undefined {
  const rows = entries.filter((document) => document.identifier === identifier);
  const [entry] = rows;
  if (entry === undefined || rows.length > 1) {
    problems.push(`${identifier}: ${entry === undefined ? UNLISTED_SOURCE : REPEATED_SOURCE}`);
    return undefined;
  }
  const file = join(...SPECIFICATIONS_DIRECTORY, FILES_DIRECTORY, ...storedPath(entry));
  if (!existsSync(join(root, file))) {
    problems.push(`${file}: ${MISSING_SOURCE}`);
    return undefined;
  }
  const bytes = readBytes(root, file, problems);
  if (bytes === undefined) {
    return undefined;
  }
  if (checksum(bytes) !== entry.checksum) {
    problems.push(`${file}: ${CHANGED_SOURCE}`);
    return undefined;
  }
  const source = { identifier: entry.identifier, edition: entry.edition, checksum: entry.checksum };
  return { file, text: bytes.toString(TEXT_ENCODING), source };
}

/** The bytes of `file` in `root`, or `undefined` after adding the failure that kept them from being read, with the
 * file's path, to `problems`. */
function readBytes(root: string, file: string, problems: string[]): Buffer | undefined {
  try {
    return readFileSync(join(root, file));
  } catch (error) {
    problems.push(`${file}: ${UNREADABLE_FILE}: ${String(error)}`);
    return undefined;
  }
}
