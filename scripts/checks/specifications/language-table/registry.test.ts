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

// Tests of the region subtags that the records of the IANA Language Subtag Registry give.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { regionSubtags } from './registry.ts';

test('gives the two-letter region subtags, ranges written out, in ascending order', () => {
  const text = [
    'File-Date: 2026-11-15',
    '%%',
    'Type: region',
    'Subtag: GB',
    'Description: United Kingdom',
    'Comments: as of 2006-03-29 GB no longer includes the Channel Islands and',
    '  Isle of Man; see GG, JE, IM',
    '%%',
    'Type: region',
    'Subtag: XY..YB',
    'Description: Private use',
    '%%',
    'Type: region',
    'Subtag: BU',
    'Deprecated: 1989-12-05',
    'Preferred-Value: MM',
    '%%',
    'Type: region',
    'Subtag: 419',
    '%%',
    'Type: script',
    'Subtag: Latn',
    '%%',
    'Type: language',
    'Subtag: ca',
  ].join('\r\n');
  const { subtags, findings } = regionSubtags('registry.txt', text);
  assert.deepEqual(findings, []);
  assert.deepEqual(subtags, ['BU', 'GB', 'XY', 'XZ', 'YA', 'YB']);
});

test('names each malformed region subtag with its line', () => {
  const text = 'Type: region\nSubtag: A1\n%%\nType: region\nSubtag: ZZ..AA\n%%\nType: region\nSubtag: gb\n%%\nType: region';
  const { subtags, findings } = regionSubtags('registry.txt', text);
  assert.deepEqual(subtags, []);
  assert.deepEqual(
    findings.map((finding) => finding.split(':', 2).join(':')),
    ['registry.txt:2', 'registry.txt:5', 'registry.txt:8', 'registry.txt:10'],
  );
});

test('reads a field whose separator has any spaces around its colon, and a folded subtag', () => {
  // The fourth review of plan Phase 3, task 10, found `Type:region` and `Subtag:CA` passed over (RFC 5646 section 3.1.1).
  const text = [
    'File-Date: 2026-11-15',
    '%%',
    'Type: region',
    'Subtag: GB',
    '%%',
    'Type:region',
    'Subtag:CA',
    '%%',
    'Type  :  region',
    'Subtag :FR',
    '%%',
    'Type: region',
    'Subtag:',
    '  DE',
    'Description: Germany',
    '%%',
    'Type:language',
    'Subtag:de',
  ].join('\n');
  const { subtags, findings } = regionSubtags('registry.txt', text);
  assert.deepEqual(findings, []);
  assert.deepEqual(subtags, ['CA', 'DE', 'FR', 'GB']);
});

test('names a repeated type or subtag, and a line that is no field, with its line', () => {
  // The fourth review of plan Phase 3, task 10, found a second subtag replacing the first (RFC 5646 section 3.1.2).
  const text = [
    'Type: region',
    'Subtag: GB',
    'Subtag: CA',
    '%%',
    'Type: region',
    'Type: language',
    'Subtag: FR',
    'Description: France',
    'Description: République française',
    '%%',
    'Subtag= DE',
    '',
    'Type: region',
    'Subtag: IT',
    '',
  ].join('\n');
  const { subtags, findings } = regionSubtags('registry.txt', text);
  assert.deepEqual(
    findings.map((finding) => finding.split(':', 2).join(':')),
    ['registry.txt:11', 'registry.txt:12', 'registry.txt:3', 'registry.txt:6'],
  );
  assert.match(findings[2] ?? '', /repeats a field that it may hold once: Subtag$/u);
  assert.match(findings[3] ?? '', /: Type$/u);
  assert.deepEqual(subtags, ['FR', 'GB', 'IT']);
});
