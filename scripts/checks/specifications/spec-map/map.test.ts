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

// Tests of the reading of the specification map's tables.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { readSpecificationMap } from './map.ts';

/** A map of two modules, one of which follows no specification, its inverse and one exception. */
export const MAP = [
  '# Specification map',
  '',
  '## 2. Modules',
  '',
  '### 2.1 `detect/`',
  '',
  '| Module | Specifications |',
  '|---|---|',
  '| `detect/held.rs` | None: the bytes that detection holds, beside `usize` |',
  '| `detect/rules/ebml.rs` | `rfc8794`, `webm-container-guidelines` |',
  '',
  '## 3. Specifications',
  '',
  '| Specification | Modules |',
  '|---|---|',
  '| `rfc8794` | `detect/rules/ebml.rs` |',
  '| `webm-container-guidelines` | `detect/rules/ebml.rs` |',
  '',
  '## 4. Source exceptions approved at G1.5',
  '',
  '| Source | What it covers | Decision |',
  '|---|---|---|',
  '| `loc-subrip` | SubRip files | Approved |',
  '',
].join('\n');

test('reads each section of the map', () => {
  const map = readSpecificationMap(MAP);
  assert.deepEqual(
    [...map.modules],
    [
      ['detect/held.rs', []],
      ['detect/rules/ebml.rs', ['rfc8794', 'webm-container-guidelines']],
    ],
  );
  assert.deepEqual(
    [...map.specifications],
    [
      ['rfc8794', ['detect/rules/ebml.rs']],
      ['webm-container-guidelines', ['detect/rules/ebml.rs']],
    ],
  );
  assert.deepEqual(map.exceptions, ['loc-subrip']);
  assert.deepEqual([map.duplicates, map.unnamed, map.unlisted, map.unfollowed], [[], [], [], []]);
});

test('names a cell that is not one code span, and a list that is neither "None" nor code spans', () => {
  // the review of G3.6's items: a source's name without its code span, before the sources that have one
  const unknown = 'nonexistent-ebml-document, `rfc8794`, `webm-container-guidelines`';
  const lists = MAP.replace('| `rfc8794`, `webm-container-guidelines` |', `| ${unknown} |`)
    .replace('None: the bytes that detection holds, beside `usize`', 'Nonexistent')
    .replace('| `webm-container-guidelines` | `detect/rules/ebml.rs` |', '| `webm-container-guidelines` | None |');
  const map = readSpecificationMap(lists);
  assert.deepEqual(map.unlisted, ['Nonexistent', unknown]);
  assert.deepEqual(map.modules.get('detect/rules/ebml.rs'), ['rfc8794', 'webm-container-guidelines']);
  // the second review of G3.6's items: "None" in section 3, whose row the comparison of the sections passed over
  assert.deepEqual(map.specifications.get('webm-container-guidelines'), []);
  assert.deepEqual(map.unfollowed, ['webm-container-guidelines']);
  const names = MAP.replace('| `detect/held.rs` |', '| detect/held.rs |')
    .replace('| `rfc8794` | `detect/rules/ebml.rs` |', '| `rfc8794` and more | `detect/rules/ebml.rs` |')
    .replace('| `loc-subrip` |', '| `loc-subrip`, `w3c-webvtt` |');
  const named = readSpecificationMap(names);
  assert.deepEqual(named.unnamed, ['detect/held.rs', '`rfc8794` and more', '`loc-subrip`, `w3c-webvtt`']);
  assert.deepEqual([[...named.modules.keys()], named.exceptions], [['detect/held.rs', 'detect/rules/ebml.rs'], ['loc-subrip']]);
  assert.deepEqual([named.unlisted, named.unfollowed], [[], []]);
});

test('names a module that two rows name', () => {
  const row = '| `detect/rules/ebml.rs` | `rfc8794`';
  const twice = MAP.replace(row, `| \`detect/held.rs\` | None |\n${row}`);
  assert.deepEqual(readSpecificationMap(twice).duplicates, ['detect/held.rs']);
});

test('reads nothing from a text without the sections', () => {
  const map = readSpecificationMap('# Specification map\n');
  assert.deepEqual([map.modules.size, map.specifications.size, map.exceptions.length], [0, 0, 0]);
});
