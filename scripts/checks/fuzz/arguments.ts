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

// The arguments of a fuzz run: the target's name, one that the fuzz workspace declares, and the duration in minutes,
// by default the scheduled smoke run's, at most the seconds that libFuzzer's duration holds; those of cargo-fuzz for
// it; and the duration that the fuzz workflow is given, which its first job checks before any setup.

import {
  BAD_MINUTES,
  BAD_TARGET,
  DEFAULT_MINUTES,
  DURATION_OPTION,
  FUZZ_RUN_ARGUMENTS,
  LIBFUZZER_SEPARATOR,
  LONGEST_RUN_MINUTES,
  LONGEST_WORKFLOW_MINUTES,
  MINUTES_PATTERN,
  RUN_LIMITS,
  SECONDS_PER_MINUTE,
  SMALL_BUILD_ARGUMENTS,
  TARGET_NAME_PATTERN,
  TARGET_SEPARATOR,
  TOO_LONG_FOR_LIBFUZZER,
  TOO_LONG_FOR_WORKFLOW,
  UNKNOWN_TARGET,
  USAGE,
  WORKFLOW_USAGE,
  WORKFLOW_VALUE,
  WORKFLOW_VARIABLE,
} from './constants.ts';

/** A fuzz run, or why the arguments give none. */
export type FuzzRun =
  | { readonly target: string; readonly minutes: number; readonly error?: undefined }
  | { readonly error: string };

/** The run that `commandArguments`, the target's name and an optional number of minutes, ask for: one of `targets`,
 * those that the fuzz workspace declares, before the seed check rewrites every target's corpus, as the third review
 * of plan Phase 3, task 20, found a misspelled name rewriting it for cargo-fuzz to refuse; and at most the minutes
 * whose seconds libFuzzer's duration holds, since a larger duration would wrap, to none at all for some. */
export function fuzzRun(commandArguments: readonly string[], targets: readonly string[]): FuzzRun {
  const [target, minutes, ...rest] = commandArguments;
  if (target === undefined || rest.length > 0) {
    return { error: USAGE };
  }
  if (!TARGET_NAME_PATTERN.test(target)) {
    return { error: `${target}: ${BAD_TARGET}` };
  }
  if (!targets.includes(target)) {
    return { error: `${target}: ${UNKNOWN_TARGET} ${targets.join(TARGET_SEPARATOR)}` };
  }
  if (minutes === undefined) {
    return { target, minutes: DEFAULT_MINUTES };
  }
  const whole = wholeMinutes(minutes);
  if (whole === undefined) {
    return { error: `${minutes}: ${BAD_MINUTES}` };
  }
  if (whole > LONGEST_RUN_MINUTES) {
    return { error: `${minutes}: ${TOO_LONG_FOR_LIBFUZZER} ${LONGEST_RUN_MINUTES}` };
  }
  return { target, minutes: whole };
}

/** The arguments of Cargo that run `target` for `minutes` with the limits of plan section 9.5, built in less memory but
 * in a job of a workflow, as `environment` tells: a runner has the memory, and its runs test more in their time. */
export function cargoFuzzArguments(target: string, minutes: number, environment: NodeJS.ProcessEnv): string[] {
  const build = environment[WORKFLOW_VARIABLE] === WORKFLOW_VALUE ? [] : SMALL_BUILD_ARGUMENTS;
  const duration = `${DURATION_OPTION}${minutes * SECONDS_PER_MINUTE}`;
  return [...FUZZ_RUN_ARGUMENTS, target, ...build, LIBFUZZER_SEPARATOR, duration, ...RUN_LIMITS];
}

/** A duration of the fuzz workflow, or why its argument gives none. */
export type WorkflowMinutes = { readonly minutes: number; readonly error?: undefined } | { readonly error: string };

/** The duration that `commandArguments`, one number of minutes, give the fuzz workflow: a whole number from 1 to the
 * longest run that a job finishes beside its other steps. */
export function workflowMinutes(commandArguments: readonly string[]): WorkflowMinutes {
  const [minutes, ...rest] = commandArguments;
  if (minutes === undefined || rest.length > 0) {
    return { error: WORKFLOW_USAGE };
  }
  const whole = wholeMinutes(minutes);
  if (whole === undefined) {
    return { error: `${minutes}: ${BAD_MINUTES}` };
  }
  if (whole > LONGEST_WORKFLOW_MINUTES) {
    return { error: `${minutes}: ${TOO_LONG_FOR_WORKFLOW} ${LONGEST_WORKFLOW_MINUTES}` };
  }
  return { minutes: whole };
}

/** Checks the duration that `commandArguments` give the fuzz workflow, and prints why it is refused; returns whether
 * the workflow may run for it. */
export function checkWorkflowMinutes(commandArguments: readonly string[]): boolean {
  const checked = workflowMinutes(commandArguments);
  if (checked.error !== undefined) {
    console.error(checked.error);
    return false;
  }
  return true;
}

/** The whole number of minutes, from 1, that `text` gives, or none. */
function wholeMinutes(text: string): number | undefined {
  return MINUTES_PATTERN.test(text) && Number.isSafeInteger(Number(text)) ? Number(text) : undefined;
}
