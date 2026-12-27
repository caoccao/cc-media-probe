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

// The lock of a run of the language tables' generator, as the third review of plan Phase 3, task 10, asked, which found
// two overlapping runs undoing each other: a directory that holds one owner file, named by its run's process and random
// digits, and the run's journal (`journal.ts`). A run makes a lock whole beside its place and renames it into place, so
// that it takes a free lock at once or not at all; a lock whose owner runs refuses the run, as the maintainer chose at
// that review. A lock whose owner no longer runs was left by an interrupted run. As the maintainer chose at the fourth
// review, which found a lock moved aside for its recovery taken by a second run in the meantime, a run takes such a
// lock over where it lies, by renaming its owner file to its own, which one run alone can do and only while that owner
// holds the lock; so the lock never leaves its place while its journal waits. A run releases its lock by removing the
// journal first, then the copies and its owner file, and then the directory, which only an empty directory leaves.

import { randomBytes } from 'node:crypto';
import { closeSync, existsSync, mkdirSync, readdirSync, rmdirSync, rmSync } from 'node:fs';
import { dirname, join } from 'node:path';

import {
  HELD_LOCK,
  JOURNAL_FILE,
  LARGEST_PROCESS,
  LOCK_ATTEMPTS,
  NO_ENTRY,
  NOT_PERMITTED,
  OWNER_PATTERN,
  OWNER_PREFIX,
  UNIQUE_BYTES,
  UNIQUE_ENCODING,
  UNIQUE_SEPARATOR,
} from './constants.ts';
import type { FileOperations } from './operations.ts';

/** A name beside `path` that no other run gives: the path, this process and random digits. */
export function uniqueName(path: string): string {
  return [path, String(process.pid), randomBytes(UNIQUE_BYTES).toString(UNIQUE_ENCODING)].join(UNIQUE_SEPARATOR);
}

/** Whether the process `owner` runs: a process that this one may not signal runs, and a number that `process.kill`
 * refuses is no process, as the fourth review of plan Phase 3, task 10, asked. */
export function isRunning(owner: number): boolean {
  try {
    process.kill(owner, 0);
    return true;
  } catch (error) {
    return (error as NodeJS.ErrnoException).code === NOT_PERMITTED;
  }
}

/** The process that the owner file `name` names, or `undefined` where it names none that `process.kill` takes. */
export function ownerProcess(name: string): number | undefined {
  const [, digits] = OWNER_PATTERN.exec(name) ?? [];
  const owner = Number(digits);
  return digits !== undefined && owner <= LARGEST_PROCESS ? owner : undefined;
}

/** The owner files of the lock `directory`, none where it is gone. */
function owners(directory: string): string[] {
  try {
    return readdirSync(directory).filter((name) => OWNER_PATTERN.test(name));
  } catch (error) {
    if ((error as NodeJS.ErrnoException).code === NO_ENTRY) {
      return [];
    }
    throw error;
  }
}

/** Renames `from` to `to`; `false` where `to` is taken or `from` is gone, as another run leaves them. */
function renamed(from: string, to: string, operations: FileOperations): boolean {
  try {
    operations.rename(from, to);
    return true;
  } catch (error) {
    if (existsSync(to) || !existsSync(from)) {
      return false;
    }
    throw error;
  }
}

/** Removes the directory `directory` where it is empty, as a release leaves it for a moment; one that another run has
 * filled since, or removed, stays as it is. */
function removeEmpty(directory: string): void {
  try {
    rmdirSync(directory);
  } catch (error) {
    if (existsSync(directory) && readdirSync(directory).length === 0) {
      throw error;
    }
  }
}

/** The refusal of a run by the lock `directory`, which `owner` holds where it is known. */
function held(directory: string, owner: number | undefined): Error {
  return new Error(owner === undefined ? `${HELD_LOCK}: ${directory}` : `${HELD_LOCK}: ${directory} (${String(owner)})`);
}

/** Takes the lock `directory` for this process; returns the name of its owner file. A free lock is made whole beside
 * its place, its owner file in it, and renamed into place. A lock whose owner runs, or that names more than one owner,
 * refuses the run. A lock whose owner no longer runs is taken over where it lies, with the journal and the copies of
 * the interrupted run for this one to undo, by renaming its owner file to this run's. Whatever was made beside the
 * lock is removed, whether or not the lock was taken, as the fourth review of plan Phase 3, task 10, asked. */
export function takeLock(directory: string, operations: FileOperations): string {
  mkdirSync(dirname(directory), { recursive: true });
  const owner = uniqueName(OWNER_PREFIX);
  const staging = uniqueName(directory);
  try {
    mkdirSync(staging);
    closeSync(operations.create(join(staging, owner)));
    for (let attempt = 0; attempt < LOCK_ATTEMPTS; attempt += 1) {
      if (renamed(staging, directory, operations)) {
        return owner;
      }
      const found = owners(directory);
      const running = found.map(ownerProcess).find((candidate) => candidate !== undefined && isRunning(candidate));
      if (running !== undefined || found.length > 1) {
        throw held(directory, running);
      }
      const [stale] = found;
      if (stale === undefined) {
        removeEmpty(directory);
      } else if (renamed(join(directory, stale), join(directory, owner), operations)) {
        return owner;
      }
    }
    throw held(directory, undefined);
  } finally {
    rmSync(staging, { recursive: true, force: true });
  }
}

/** Empties the lock `directory` but for its owner file `owner`: first its journal, which retires the run that it
 * records, so that no run undoes that run once any copy is gone, as the fourth review of plan Phase 3, task 10, asked;
 * then the copies and any other file. */
export function emptyLock(directory: string, owner: string, operations: FileOperations): void {
  operations.remove(join(directory, JOURNAL_FILE));
  for (const name of readdirSync(directory)) {
    if (name !== owner) {
      operations.remove(join(directory, name));
    }
  }
}

/** Removes the lock `directory` that this process holds as `owner`: its files, its owner file last, and then the
 * directory unless another run has taken it since. */
export function releaseLock(directory: string, owner: string, operations: FileOperations): void {
  emptyLock(directory, owner, operations);
  operations.remove(join(directory, owner));
  removeEmpty(directory);
}
