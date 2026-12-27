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

// The journal of a run of the language tables' generator, kept in its lock, as the maintainer chose at the third review
// of plan Phase 3, task 10, which found the tables from before kept in an interrupted run's memory alone. Before any
// table is replaced, each table's bytes from before are copied into the lock, and the journal, written whole and then
// renamed into place, names each table, the file of its new text and its copy. As the fourth review asked, which found
// a copied checkout's recovery writing the tables of the checkout that it was copied from, a table is named by its path
// in the checkout and its new text's file by its name beside it, and an interrupted run is undone only where every
// entry names one of this checkout's tables, the name of a new text of that table and its own copy; otherwise nothing
// is changed, as the maintainer chose. Undoing gives each table its copy, where its bytes differ, or removes it where
// it had none, then removes the new texts' files, each step tried whatever the others give.

import { copyFileSync, existsSync, readFileSync, renameSync, writeFileSync } from 'node:fs';
import { basename, dirname, join } from 'node:path';

import { TEXT_ENCODING } from '../../constants.ts';
import { isText } from '../../json-values.ts';
import {
  JOURNAL_FILE,
  PARTIAL_SUFFIX,
  PREPARED_PATTERN,
  PREPARED_SUFFIX,
  PREVIOUS_PREFIX,
  RECOVERED_TABLE,
  UNIQUE_SEPARATOR,
  UNRESTORED_TABLE,
  UNTRUSTED_JOURNAL,
} from './constants.ts';
import { uniqueName } from './lock.ts';
import type { FileOperations } from './operations.ts';

/** A table to write: its path in the checkout, by component, and its new text. */
export interface Replacement {
  readonly table: readonly string[];
  readonly text: string;
}

/** A table of a run: its path in the checkout, by component, the name of its new text's file beside it, and its copy's
 * name in the lock where it had bytes. */
export interface JournalEntry {
  readonly table: readonly string[];
  readonly prepared: string;
  readonly previous: string | undefined;
}

/** The file of the table `table` in the checkout `root`. */
export function tablePath(root: string, { table }: { readonly table: readonly string[] }): string {
  return join(root, ...table);
}

/** The file of the new text of `entry`'s table in the checkout `root`. */
export function preparedPath(root: string, entry: JournalEntry): string {
  return join(dirname(tablePath(root, entry)), entry.prepared);
}

/** The entries of a run that makes `replacements` in the checkout `root`, with their texts, written to the journal of
 * `lock` once each table's bytes from before are copied into it. */
export function writeJournal(
  root: string,
  lock: string,
  replacements: readonly Replacement[],
): (JournalEntry & Replacement)[] {
  const entries = replacements.map(({ table, text }, index): JournalEntry & Replacement => {
    const path = tablePath(root, { table });
    const prepared = uniqueName(basename(path)) + PREPARED_SUFFIX;
    if (!existsSync(path)) {
      return { table, prepared, previous: undefined, text };
    }
    const previous = PREVIOUS_PREFIX + String(index);
    copyFileSync(path, join(lock, previous));
    return { table, prepared, previous, text };
  });
  const journal = join(lock, JOURNAL_FILE);
  const recorded: JournalEntry[] = entries.map(({ table, prepared, previous }) => ({ table, prepared, previous }));
  writeFileSync(journal + PARTIAL_SUFFIX, JSON.stringify(recorded));
  renameSync(journal + PARTIAL_SUFFIX, journal);
  return entries;
}

/** Runs each of `steps`, whatever the others give; the failures, in order. */
export function attemptAll(steps: readonly (() => void)[]): unknown[] {
  const failures: unknown[] = [];
  for (const step of steps) {
    try {
      step();
    } catch (error) {
      failures.push(error);
    }
  }
  return failures;
}

/** Gives the file `path` the bytes of `copy` where they differ, so that a table that has them needs no write, or
 * removes it where it had none. */
function restore(path: string, copy: string | undefined, operations: FileOperations): void {
  if (copy === undefined) {
    operations.remove(path);
  } else if (!existsSync(path) || !readFileSync(path).equals(readFileSync(copy))) {
    operations.copy(copy, path);
  }
}

/** The steps that undo `entries` of the run whose lock is `lock` in the checkout `root`: each table given its copy, or
 * removed where it had none, then each of `prepared`, the new texts' files, removed. */
export function undoing(
  root: string,
  lock: string,
  entries: readonly JournalEntry[],
  prepared: readonly string[],
  operations: FileOperations,
): (() => void)[] {
  return [
    ...entries.map(
      (entry) => (): void =>
        restore(tablePath(root, entry), entry.previous === undefined ? undefined : join(lock, entry.previous), operations),
    ),
    ...prepared.map((file) => (): void => operations.remove(file)),
  ];
}

/** Whether `table`, a path by component, is `known`. */
function isTable(known: readonly string[], table: unknown): boolean {
  return Array.isArray(table) && table.length === known.length && known.every((part, position) => part === table[position]);
}

/** Whether every entry of `entries` names one of `tables` that no entry before it names, a name of a new text of that
 * table, and the copy of its own place in the journal. */
function isTrusted(entries: readonly unknown[], tables: readonly (readonly string[])[]): entries is JournalEntry[] {
  const named = entries.map((entry) => (entry ?? {}) as Partial<Record<keyof JournalEntry, unknown>>);
  return named.every(({ table, prepared, previous }, index) => {
    const known = tables.find((candidate) => isTable(candidate, table));
    if (known === undefined || !isText(prepared)) {
      return false;
    }
    const name = basename(join(...known)) + UNIQUE_SEPARATOR;
    return (
      named.findIndex((other) => isTable(known, other.table)) === index &&
      prepared.startsWith(name) &&
      PREPARED_PATTERN.test(prepared.slice(name.length)) &&
      (previous === undefined || previous === PREVIOUS_PREFIX + String(index))
    );
  });
}

/** The value of the journal `text`, or `undefined` where it is no JSON, which `writeJournal` never leaves. */
function parsed(text: string): unknown {
  try {
    return JSON.parse(text);
  } catch {
    return undefined;
  }
}

/** Undoes the run whose lock `lock` an interrupted run left in the checkout `root`, from its journal, once each entry
 * names one of `tables` and its own files; a lock without a journal replaced no table. Throws, having changed nothing,
 * where an entry names any other file, and throws every failure once every step was tried. */
export function recoverJournal(
  root: string,
  lock: string,
  tables: readonly (readonly string[])[],
  operations: FileOperations,
): void {
  const journal = join(lock, JOURNAL_FILE);
  if (!existsSync(journal)) {
    return;
  }
  const entries = parsed(readFileSync(journal, TEXT_ENCODING));
  if (!Array.isArray(entries) || !isTrusted(entries, tables)) {
    throw new Error(`${UNTRUSTED_JOURNAL}: ${lock}`);
  }
  const prepared = entries.map((entry) => preparedPath(root, entry));
  const failures = attemptAll(undoing(root, lock, entries, prepared, operations));
  if (failures.length > 0) {
    throw new AggregateError(failures, UNRESTORED_TABLE);
  }
  console.log(RECOVERED_TABLE, ...entries.map((entry) => join(...entry.table)));
}
