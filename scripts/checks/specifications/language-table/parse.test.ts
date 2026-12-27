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

// Tests of the rows of the ISO 639-2 code list and the entries that they give.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { tableEntries } from './parse.ts';

test('gives each code the ISO 639-1 code, or else its terminology code, or else itself', () => {
  const text = '\uFEFFaar||aa|Afar|afar\r\nace|||Achinese|aceh\r\nfre|fra|fr|French|français\r\ntib|bod|bo|Tibetan|tibétain';
  const { entries, terminology, findings } = tableEntries('list.txt', text);
  assert.deepEqual(findings, []);
  assert.deepEqual(terminology, ['bod', 'fra']);
  assert.deepEqual(entries, [
    { code: 'aar', subtag: 'aa' },
    { code: 'ace', subtag: 'ace' },
    { code: 'bod', subtag: 'bo' },
    { code: 'fra', subtag: 'fr' },
    { code: 'fre', subtag: 'fr' },
    { code: 'tib', subtag: 'bo' },
  ]);
});

test('passes over the range reserved for local use and an empty line', () => {
  const { entries, findings } = tableEntries('list.txt', 'qaa-qtz|||Reserved for local use|réservée\n\nund|||Undetermined|indéterminée\n');
  assert.deepEqual(findings, []);
  assert.deepEqual(entries, [{ code: 'und', subtag: 'und' }]);
});

test('names a range other than the one reserved for local use as a malformed row', () => {
  // The fourth review of plan Phase 3, task 10, found the reversed range `zzz-aaa` passed over.
  const text = 'zzz-aaa|||Reversed|inversée\naaa-zzz|||All|tous\nqaa-qtz|||Reserved for local use|réservée\n';
  const { entries, findings } = tableEntries('list.txt', text);
  assert.deepEqual(entries, []);
  assert.deepEqual(
    findings.map((finding) => finding.split(':', 2).join(':')),
    ['list.txt:1', 'list.txt:2'],
  );
});

test('names each malformed row and each repeated code with its line', () => {
  const text = 'ab||a|A|a\nabc|abcd||A|a\nabc||ab|A\nabc||ab|A|a\nabc||ab|A|a\nmis||1|A|a';
  const { entries, findings } = tableEntries('list.txt', text);
  assert.deepEqual(entries, [{ code: 'abc', subtag: 'ab' }]);
  assert.deepEqual(
    findings.map((finding) => finding.split(':', 2).join(':')),
    ['list.txt:1', 'list.txt:2', 'list.txt:3', 'list.txt:5', 'list.txt:6'],
  );
  assert.match(findings[3] ?? '', /gives a code twice: abc$/u);
});
