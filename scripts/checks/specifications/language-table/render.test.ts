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

// Tests of the Rust text of the language table.

import assert from 'node:assert/strict';
import { test } from 'node:test';

import { REGION_FILE, TERMINOLOGY_FILE } from './constants.ts';
import { packedLines, renderPacked, renderTable } from './render.ts';

const source = { identifier: 'loc-iso-639-2', edition: 'Living', checksum: 'a'.repeat(64) };

test('writes the codes before m and the rest into two files, each with its count', () => {
  const entries = [
    { code: 'aar', subtag: 'aa' },
    { code: 'lus', subtag: 'lus' },
    { code: 'mis', subtag: 'mis' },
  ];
  const [first, second] = renderTable(entries, source);
  assert.equal(first?.fileName, 'codes_through_l.rs');
  assert.equal(second?.fileName, 'codes_from_m.rs');
  assert.match(first?.text ?? '', /^\/\*\n\* Copyright \(c\) 2026-2027\. caoccao\.com Sam Cao\n\* All rights reserved\.\n/u);
  assert.match(first?.text ?? '', /\npub const CODES_THROUGH_L: \[\(\[u8; 3\], &str\); 2\] = \[\n {2}\(\*b"aar", "aa"\),\n {2}\(\*b"lus", "lus"\),\n\];\n$/u);
  assert.match(second?.text ?? '', /\npub const CODES_FROM_M: \[\(\[u8; 3\], &str\); 1\] = \[\n {2}\(\*b"mis", "mis"\),\n\];\n$/u);
  assert.match(second?.text ?? '', /\n\/\/! "Living", whose SHA-256 checksum is\n\/\/! `a{64}`\. Do not edit it\.\n/u);
});

test('keeps every line within 120 characters', () => {
  for (const file of renderTable([{ code: 'aar', subtag: 'aa' }], { ...source, edition: 'e'.repeat(80) })) {
    for (const line of file.text.split('\n')) {
      assert.ok(line.length <= 120, line);
    }
  }
});

test('packs short codes as many to a line as fit 120 characters, as rustfmt lays them out', () => {
  const codes = Array.from({ length: 30 }, (_, index) => String.fromCharCode(65 + Math.floor(index / 26), 65 + (index % 26)));
  const lines = packedLines(codes);
  assert.equal(lines.length, 3);
  assert.equal(lines[0], `  ${codes.slice(0, 14).map((code) => `*b"${code}",`).join(' ')}`);
  assert.equal(lines[0]?.length, 113);
  assert.equal(lines[2], '  *b"BC", *b"BD",');
  assert.deepEqual(packedLines([]), []);
});

test('writes the terminology codes and the region subtags each into a file of one packed constant', () => {
  const terminology = renderPacked(TERMINOLOGY_FILE, ['bod', 'fra'], source);
  assert.equal(terminology.fileName, 'terminology_codes.rs');
  assert.match(terminology.text, /\npub const TERMINOLOGY_CODES: \[\[u8; 3\]; 2\] = \[\n {2}\*b"bod", \*b"fra",\n\];\n$/u);
  assert.match(terminology.text, /\n\/\/! so it refuses these, as the maintainer chose at the review of plan Phase 3, task 10\.\n/u);
  const regions = renderPacked(REGION_FILE, ['CA', 'GB'], { ...source, identifier: 'iana-language-subtag-registry' });
  assert.equal(regions.fileName, 'region_subtags.rs');
  assert.match(regions.text, /\npub const REGION_SUBTAGS: \[\[u8; 2\]; 2\] = \[\n {2}\*b"CA", \*b"GB",\n\];\n$/u);
  assert.match(regions.text, /from `iana-language-subtag-registry`, of the edition\n/u);
});
