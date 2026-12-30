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

// The groups of the check run's steps that a command line selects: those that share one build without an argument, so
// that a run on a developer's machine is fast, and one group where CI names it, each on a runner of its own.

import { CHECK_GROUPS, LOCAL_GROUPS } from './constants.ts';

/** A group of the check run's steps. */
export type CheckGroup = (typeof CHECK_GROUPS)[number];

/** The groups that `commandArguments` select: the local ones without an argument, the one that a single argument names, and
 * none otherwise, a name that is no group's or more than one argument. */
export function selectedGroups(commandArguments: readonly string[]): readonly CheckGroup[] | undefined {
  if (commandArguments.length === 0) {
    return LOCAL_GROUPS;
  }
  const [name, ...rest] = commandArguments;
  const group = CHECK_GROUPS.find((candidate) => candidate === name);
  return group === undefined || rest.length > 0 ? undefined : [group];
}
