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

// Replaces the language tables as one, under a lock, as the reviews of plan Phase 3, task 10, asked: the second found
// three tables written and the fourth not; the third found a failed run removing files that it never made, an
// overlapping run undone by a stale rollback, a failed cleanup keeping a table new, and an interrupted run leaving a
// mixed set; and the fourth found the lock freed while an interrupted run was undone, a run reading its inputs before
// undoing one, and a failed run restoring tables that it never replaced. A run takes the lock and keeps it to the end:
// it first undoes an interrupted run from the journal in the lock, and only then reads its inputs (`prepare`); copies
// each table's bytes from before into the lock and writes the journal; creates each new text's file, of a unique name,
// before it writes into it; renames each into place; and removes the journal, after which no run undoes it. A failure
// gives back only the tables that the run renamed and removes only the files that it made, each step tried whatever
// the others give, and the lock is released only where every step was undone; otherwise its journal lets the next run
// undo the rest.

import { join } from 'node:path';

import { JOURNAL_FILE, LOCK_LEFT, UNDONE_IN_PART, UNREPLACED_TABLE } from './constants.ts';
import {
  attemptAll,
  type JournalEntry,
  preparedPath,
  recoverJournal,
  type Replacement,
  tablePath,
  undoing,
  writeJournal,
} from './journal.ts';
import { emptyLock, releaseLock, takeLock } from './lock.ts';
import { createFile, FILE_OPERATIONS, type FileOperations } from './operations.ts';

/** The failure that stopped a replacement, and those that kept it from being undone. */
interface Failure {
  readonly failure: unknown;
  readonly undoing: readonly unknown[];
}

/** The texts of `error`, and of each failure that it gathers. */
function failureTexts(error: unknown): string[] {
  return [error, ...(error instanceof AggregateError ? (error.errors as unknown[]) : [])].map(String);
}

/** Takes the lock `lock` and undoes the run that an interrupted run left in it, in the checkout `root`, whose tables
 * are among `tables`; the name of this run's owner file, or `undefined` after adding the failure to `problems`. Where
 * the lock is taken but the run cannot be undone, it keeps the journal for the next run. */
function recoveredLock(
  root: string,
  tables: readonly (readonly string[])[],
  lock: string,
  problems: string[],
  operations: FileOperations,
): string | undefined {
  try {
    const owner = takeLock(lock, operations);
    recoverJournal(root, lock, tables, operations);
    emptyLock(lock, owner, operations);
    return owner;
  } catch (error) {
    problems.push(UNREPLACED_TABLE, ...failureTexts(error));
    return undefined;
  }
}

/** Replaces each table of `replacements` in the checkout `root`, under the lock `lock` that this run holds; the failure
 * that stopped it, once what it did is undone, or `undefined`. */
function replaced(
  root: string,
  lock: string,
  replacements: readonly Replacement[],
  operations: FileOperations,
): Failure | undefined {
  const renamed: JournalEntry[] = [];
  const made: string[] = [];
  try {
    const entries = writeJournal(root, lock, replacements);
    for (const entry of entries) {
      createFile(preparedPath(root, entry), entry.text, operations, made);
    }
    // A file renamed into place leaves its unique name to no file, so removing that name when undoing removes nothing.
    for (const entry of entries) {
      operations.rename(preparedPath(root, entry), tablePath(root, entry));
      renamed.push(entry);
    }
    operations.remove(join(lock, JOURNAL_FILE));
    return undefined;
  } catch (failure) {
    return { failure, undoing: attemptAll(undoing(root, lock, renamed, made, operations)) };
  }
}

/** Under the lock `lock`, undoes an interrupted run, then replaces the tables of the checkout `root` that `prepare`
 * gives, all of them or none; `prepare` gives `undefined` where the inputs refuse the run, having added the problems
 * to `problems`. `tables` are the tables that the generator writes, by component, the only files that the journal of
 * an interrupted run may name. Whether the tables were replaced; each failure is added to `problems`. */
export function replaceTables(
  root: string,
  tables: readonly (readonly string[])[],
  lock: string,
  prepare: () => readonly Replacement[] | undefined,
  problems: string[],
  operations: FileOperations = FILE_OPERATIONS,
): boolean {
  const owner = recoveredLock(root, tables, lock, problems, operations);
  if (owner === undefined) {
    return false;
  }
  const replacements = prepare();
  const failed = replacements === undefined ? undefined : replaced(root, lock, replacements, operations);
  if (failed !== undefined) {
    problems.push(UNREPLACED_TABLE, ...[failed.failure, ...failed.undoing].map(String));
    if (failed.undoing.length > 0) {
      problems.push(UNDONE_IN_PART);
      return false;
    }
  }
  try {
    releaseLock(lock, owner, operations);
  } catch (error) {
    problems.push(LOCK_LEFT, String(error));
  }
  return replacements !== undefined && failed === undefined;
}
