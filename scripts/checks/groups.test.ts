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

// Tests of the selection of the check run's groups.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import {
  CHECK_GROUPS,
  COVERAGE_GROUP,
  LOCAL_GROUPS,
  SEPARATE_BUILDS_GROUP,
  TESTS_GROUP,
  WITHOUT_ZLIB_GROUP,
} from './constants.ts';
import { selectedGroups } from './groups.ts';

test('selects the groups that share one build without an argument', () => {
  assert.deepEqual(selectedGroups([]), LOCAL_GROUPS);
  const others = CHECK_GROUPS.filter((group) => !LOCAL_GROUPS.some((own) => own === group));
  assert.deepEqual(others, [SEPARATE_BUILDS_GROUP, WITHOUT_ZLIB_GROUP, COVERAGE_GROUP]);
});

test('selects each group by its name', () => {
  for (const group of CHECK_GROUPS) {
    assert.deepEqual(selectedGroups([group]), [group]);
  }
});

test('selects nothing for a name that is no group or for more than one argument', () => {
  assert.equal(selectedGroups(['lints']), undefined);
  assert.equal(selectedGroups([TESTS_GROUP, COVERAGE_GROUP]), undefined);
});
