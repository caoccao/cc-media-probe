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

// Directories that a check needs only while it runs.

import { rmSync } from 'node:fs';

import { REMOVAL } from './constants.ts';

/** Gives what `work` returns, with each of `directories` removed behind it, whether it succeeds, fails or throws. What
 * a run that was stopped left of them is removed ahead of it. */
export function withoutLeftovers<Result>(directories: readonly string[], work: () => Result): Result {
  const clear = (): void => directories.forEach((directory) => rmSync(directory, REMOVAL));
  clear();
  try {
    return work();
  } finally {
    clear();
  }
}
