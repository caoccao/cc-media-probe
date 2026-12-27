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

// The file operations with which a run of the language tables' generator takes its lock and replaces and restores its
// tables: a file created only where none is, its text written, a rename, a copy and a removal that passes over a
// missing file. A test gives operations of its own to make one fail at a chosen step, as the third review of plan
// Phase 3, task 10, asked, which found the rollback's test never reaching a rename.

import { closeSync, copyFileSync, openSync, renameSync, rmSync, writeFileSync } from 'node:fs';

import { EXCLUSIVE_FLAG } from './constants.ts';

/** The operations of a replacement. */
export interface FileOperations {
  readonly create: (path: string) => number;
  readonly write: (descriptor: number, text: string) => void;
  readonly rename: (from: string, to: string) => void;
  readonly copy: (from: string, to: string) => void;
  readonly remove: (path: string) => void;
}

/** The operations of the file system. */
export const FILE_OPERATIONS: FileOperations = {
  create: (path) => openSync(path, EXCLUSIVE_FLAG),
  write: (descriptor, text) => writeFileSync(descriptor, text),
  rename: (from, to) => renameSync(from, to),
  copy: (from, to) => copyFileSync(from, to),
  remove: (path) => rmSync(path, { force: true }),
};

/** Creates the file `path` where no file is, adds it to `made` once it exists, and only then writes `text` into it, so
 * that a write that fails leaves a file that its run knows to remove, as the fourth review of plan Phase 3, task 10,
 * asked, which found a file created by a write that then failed left behind. */
export function createFile(path: string, text: string, operations: FileOperations, made: string[]): void {
  const descriptor = operations.create(path);
  made.push(path);
  try {
    operations.write(descriptor, text);
  } finally {
    closeSync(descriptor);
  }
}
