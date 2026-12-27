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

// The Rust text of the language tables' files: the copyright header, the documentation with the source's identifier,
// edition and checksum, and one constant in ascending order, laid out as `cargo fmt` lays it out, so that it keeps it
// as written: the code table one entry a line, and a packed constant of short codes as many to a line as fit.

import { HEADER_BODY, HEADER_OPENING } from '../../script-structure/constants.ts';
import { EMPTY } from '../constants.ts';
import {
  CHECKSUM_CLOSING,
  CHECKSUM_LINE_OPENING,
  CONSTANT_CLOSING,
  CONSTANT_DOCUMENTATION_CLOSING,
  CONSTANT_DOCUMENTATION_OPENING,
  CONSTANT_OPENING,
  CONSTANT_TYPE,
  COPYRIGHT_LINE,
  DOCUMENTATION_LINES,
  EDITION_CLOSING,
  EDITION_OPENING,
  ENTRY_CLOSING,
  ENTRY_MIDDLE,
  ENTRY_OPENING,
  LINE_END,
  LINE_WIDTH,
  PACKED_CLOSING,
  PACKED_DOCUMENTATION_CLOSING,
  PACKED_DOCUMENTATION_OPENING,
  PACKED_INDENT,
  PACKED_OPENING,
  PACKED_SEPARATOR,
  PACKED_TYPE_MIDDLE,
  PACKED_TYPE_OPENING,
  REGION_FILE,
  SECOND_FILE_START,
  SOURCE_CLOSING,
  SOURCE_OPENING,
  TABLE_CLOSING,
  TABLE_FILES,
  TERMINOLOGY_FILE,
} from './constants.ts';
import type { TableEntry } from './parse.ts';

/** One file of the table: its name, its constant, and the words that describe its codes. */
type TableFile = (typeof TABLE_FILES)[number];
/** A file of one packed constant of short codes. */
type PackedFile = typeof TERMINOLOGY_FILE | typeof REGION_FILE;

/** The source that a table is written from: its identifier, edition and checksum in the manifest. */
export interface TableSource {
  readonly identifier: string;
  readonly edition: string;
  readonly checksum: string;
}

/** One file of the table, by name, with its text. */
export interface RenderedFile {
  readonly fileName: string;
  readonly text: string;
}

/** The entries of `entries` that each file of the table holds: those before `SECOND_FILE_START`, and the rest. */
export function tablePartitions(entries: readonly TableEntry[]): [TableEntry[], TableEntry[]] {
  return [
    entries.filter((entry) => entry.code < SECOND_FILE_START),
    entries.filter((entry) => entry.code >= SECOND_FILE_START),
  ];
}

/** The two files of the table of `entries`, which are in ascending order of code, written from `source`. */
export function renderTable(entries: readonly TableEntry[], source: TableSource): RenderedFile[] {
  const [first, second] = TABLE_FILES;
  const [before, after] = tablePartitions(entries);
  return [renderFile(first, before, source), renderFile(second, after, source)];
}

/** The file of the packed constant of `file`, which holds `codes` in ascending order, written from `source`: the
 * terminology codes of the code list, or the region subtags of the registry. */
export function renderPacked(file: PackedFile, codes: readonly string[], source: TableSource): RenderedFile {
  const type = PACKED_TYPE_OPENING + String(file.width) + PACKED_TYPE_MIDDLE + String(codes.length);
  return written(file.fileName, file.documentation, source, [
    PACKED_DOCUMENTATION_OPENING + file.description + PACKED_DOCUMENTATION_CLOSING,
    CONSTANT_OPENING + file.constant + type + CONSTANT_CLOSING,
    ...packedLines(codes),
    TABLE_CLOSING,
  ]);
}

/** The lines of `codes`, each a byte string followed by a comma, as many to a line as fit the width. */
export function packedLines(codes: readonly string[]): string[] {
  const lines: string[] = [];
  for (const code of codes) {
    const item = PACKED_OPENING + code + PACKED_CLOSING;
    const last = lines.at(-1);
    const joined = last === undefined ? undefined : last + PACKED_SEPARATOR + item;
    if (joined === undefined || joined.length > LINE_WIDTH) {
      lines.push(PACKED_INDENT + item);
    } else {
      lines[lines.length - 1] = joined;
    }
  }
  return lines;
}

/** The text of `file`, which holds `entries`. */
function renderFile(file: TableFile, entries: readonly TableEntry[], source: TableSource): RenderedFile {
  return written(file.fileName, DOCUMENTATION_LINES, source, [
    CONSTANT_DOCUMENTATION_OPENING + file.description + CONSTANT_DOCUMENTATION_CLOSING,
    CONSTANT_OPENING + file.constant + CONSTANT_TYPE + String(entries.length) + CONSTANT_CLOSING,
    ...entries.map((entry) => ENTRY_OPENING + entry.code + ENTRY_MIDDLE + entry.subtag + ENTRY_CLOSING),
    TABLE_CLOSING,
  ]);
}

/** The file `fileName`: the header, `documentation`, the source, and the lines of its `constant`. */
function written(
  fileName: string,
  documentation: readonly string[],
  source: TableSource,
  constant: readonly string[],
): RenderedFile {
  const lines = [
    HEADER_OPENING,
    COPYRIGHT_LINE,
    ...HEADER_BODY,
    EMPTY,
    ...documentation,
    SOURCE_OPENING + source.identifier + SOURCE_CLOSING,
    EDITION_OPENING + source.edition + EDITION_CLOSING,
    CHECKSUM_LINE_OPENING + source.checksum + CHECKSUM_CLOSING,
    EMPTY,
    ...constant,
  ];
  return { fileName, text: lines.map((line) => line + LINE_END).join(EMPTY) };
}
