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

// Tests of the arguments of a fuzz run.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { cargoFuzzArguments, checkWorkflowMinutes, fuzzRun, workflowMinutes } from './arguments.ts';

/** The targets that the fuzz workspace declares. */
const TARGETS = ['toy', 'toy_codec', 'detection', 'probe', 'readers', 'values', 'id3v2_skip'];

test('takes a target and a duration, by default five minutes', () => {
  assert.deepEqual(fuzzRun(['toy_codec'], TARGETS), { target: 'toy_codec', minutes: 5 });
  assert.deepEqual(fuzzRun(['probe', '30'], TARGETS), { target: 'probe', minutes: 30 });
  assert.deepEqual(fuzzRun(['id3v2_skip', '240'], TARGETS), { target: 'id3v2_skip', minutes: 240 });
});

test('refuses a target that the fuzz workspace does not declare, before the seed check rewrites the corpus', () => {
  // A misspelled target ran the golden suite, which rewrote every target's corpus, before cargo-fuzz refused it, as
  // the third review of plan Phase 3, task 20, found.
  const unknown = (target: string) => ({
    error: `${target}: not a target of fuzz/Cargo.toml, whose targets are ${TARGETS.join(', ')}`,
  });
  assert.deepEqual(fuzzRun(['toy_codex'], TARGETS), unknown('toy_codex'));
  assert.deepEqual(fuzzRun(['toy_codex', '30'], TARGETS), unknown('toy_codex'));
  assert.deepEqual(fuzzRun(['toy'], []), { error: 'toy: not a target of fuzz/Cargo.toml, whose targets are ' });
});

test('refuses a duration whose seconds libFuzzer\'s signed 32-bit duration does not hold', () => {
  // 35,791,394 minutes are 2,147,483,640 seconds, within 2^31 - 1; one more minute is beyond it.
  assert.deepEqual(fuzzRun(['toy', '35791394'], TARGETS), { target: 'toy', minutes: 35_791_394 });
  const tooLong = (minutes: string) => ({
    error: `${minutes}: more minutes than libFuzzer's duration holds, at most 35791394`,
  });
  assert.deepEqual(fuzzRun(['toy', '35791395'], TARGETS), tooLong('35791395'));
  // 2^30 minutes are 15 times 2^32 seconds, which wrap to 0, a run without an end.
  assert.deepEqual(fuzzRun(['toy', '1073741824'], TARGETS), tooLong('1073741824'));
});

test('builds in less memory outside a workflow, whose timed runs test more with the default', () => {
  const limits = ['--', '-max_total_time=300', '-timeout=5', '-rss_limit_mb=1024', '-max_len=1048576'];
  const small = ['fuzz', 'run', 'toy', '--codegen-units', '16', ...limits];
  assert.deepEqual(cargoFuzzArguments('toy', 5, {}), small);
  assert.deepEqual(cargoFuzzArguments('toy', 5, { GITHUB_ACTIONS: '' }), small);
  assert.deepEqual(cargoFuzzArguments('toy', 5, { GITHUB_ACTIONS: 'true' }), ['fuzz', 'run', 'toy', ...limits]);
});

test('refuses missing or extra arguments, a name that is no target name and a duration of no whole minutes', () => {
  const usage = { error: 'usage: node scripts/fuzz.ts <target> [minutes]' };
  assert.deepEqual(fuzzRun([], TARGETS), usage);
  assert.deepEqual(fuzzRun(['toy', '5', 'more'], TARGETS), usage);
  assert.deepEqual(fuzzRun(['../toy'], TARGETS), { error: '../toy: not a target name' });
  assert.deepEqual(fuzzRun(['Toy'], TARGETS), { error: 'Toy: not a target name' });
  assert.deepEqual(fuzzRun(['-runs=1'], TARGETS), { error: '-runs=1: not a target name' });
  for (const minutes of ['0', '-5', '1.5', '05', 'five', '99999999999999999999']) {
    assert.deepEqual(fuzzRun(['toy', minutes], TARGETS), { error: `${minutes}: not a whole number of minutes from 1` });
  }
});

test('gives the fuzz workflow a whole number of minutes up to the 240 that a job finishes beside its setup', () => {
  assert.deepEqual(workflowMinutes(['5']), { minutes: 5 });
  assert.deepEqual(workflowMinutes(['240']), { minutes: 240 });
  assert.deepEqual(workflowMinutes(['241']), { error: '241: more minutes than the fuzz workflow runs, at most 240' });
  assert.deepEqual(workflowMinutes(['360']), { error: '360: more minutes than the fuzz workflow runs, at most 240' });
  for (const minutes of ['0', '-5', '1.5', '', 'five']) {
    assert.deepEqual(workflowMinutes([minutes]), { error: `${minutes}: not a whole number of minutes from 1` });
  }
  const usage = { error: 'usage: node scripts/fuzz-workflow-minutes.ts <minutes>' };
  assert.deepEqual(workflowMinutes([]), usage);
  assert.deepEqual(workflowMinutes(['5', '5']), usage);
  assert.equal(checkWorkflowMinutes(['30']), true);
  const printed: unknown[] = [];
  const printError = console.error;
  console.error = (...values: unknown[]) => printed.push(...values);
  try {
    assert.equal(checkWorkflowMinutes(['300']), false);
  } finally {
    console.error = printError;
  }
  assert.deepEqual(printed, ['300: more minutes than the fuzz workflow runs, at most 240']);
});
