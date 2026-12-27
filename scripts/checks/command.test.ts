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

// Tests of the profile that the scripts' commands are given.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { profiled } from './command.ts';
import { ALWAYS_RELEASE, CARGO, DEBUG_BUILDS_VARIABLE, GIT, RELEASE } from './constants.ts';
import { ROBUSTNESS_ARGUMENTS, TESTS_ARGUMENTS } from './steps.ts';

test('keeps the release profile without the variable', () => {
  assert.deepEqual(profiled(CARGO, TESTS_ARGUMENTS, {}), TESTS_ARGUMENTS);
});

test('builds the debug version of a Cargo command where the variable is set, of any value', () => {
  for (const value of ['1', '']) {
    const given = profiled(CARGO, TESTS_ARGUMENTS, { [DEBUG_BUILDS_VARIABLE]: value });
    assert.ok(!given.includes(RELEASE));
    assert.deepEqual(given, ['test', '--quiet', '--locked', '--workspace', '--all-features']);
  }
});

test('keeps a profile that a command names itself, and the arguments of other programs', () => {
  const environment = { [DEBUG_BUILDS_VARIABLE]: '1' };
  assert.deepEqual(profiled(CARGO, ROBUSTNESS_ARGUMENTS, environment), ROBUSTNESS_ARGUMENTS);
  assert.ok(ALWAYS_RELEASE.every((argument) => ROBUSTNESS_ARGUMENTS.includes(argument)));
  assert.deepEqual(profiled(GIT, ['log', RELEASE], environment), ['log', RELEASE]);
});
