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

// Tests of the check of the specification map: the modules, the documents, the two sections and the exceptions.

import assert from 'node:assert/strict';
import { mkdirSync, mkdtempSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import {
  checkDocuments,
  checkSpecificationMap,
  compareExceptions,
  compareModules,
  compareSections,
  libraryModules,
} from './check.ts';
import { checkDocuments as checkDocumentManifest } from '../documents/check.ts';
import { readSpecificationMap } from './map.ts';
import { MAP } from './map.test.ts';

const FILE = 'spec-map.md';

test('takes the modules of the areas, not the module roots or the tests', () => {
  const files = [
    'crates/cc-media-probe/src/detect/held.rs',
    'crates/cc-media-probe/src/detect/mod.rs',
    'crates/cc-media-probe/src/detect/tests/checks.rs',
    'crates/cc-media-probe/src/detect/rules/tests.rs',
    'crates/cc-media-probe/src/utilities/widths.rs',
    'crates/cc-media-probe/src/input/blocks.rs',
    'crates/cc-media-probe/src/lib.rs',
    'crates/cc-media-probe-cli/src/detect/held.rs',
    'crates/cc-media-probe/src/detect/notes.md',
  ];
  assert.deepEqual(libraryModules(files), ['detect/held.rs', 'utilities/widths.rs']);
});

test('names a module that the map lacks and a row without a module', () => {
  const mapped = ['detect/held.rs', 'detect/gone.rs'];
  assert.deepEqual(compareModules(FILE, mapped, ['detect/held.rs', 'detect/new.rs']), [
    'spec-map.md: detect/new.rs: a module of the library that the map does not name',
    'spec-map.md: detect/gone.rs: names no module of the library',
  ]);
});

test('names a specification that no manifest holds, in either section and among the exceptions', () => {
  const map = readSpecificationMap(MAP);
  assert.deepEqual(checkDocuments(FILE, map, new Set(['rfc8794', 'webm-container-guidelines', 'loc-subrip'])), []);
  assert.deepEqual(checkDocuments(FILE, map, new Set(['rfc8794'])), [
    'spec-map.md: names no document of the manifests: webm-container-guidelines',
    'spec-map.md: names no document of the manifests: loc-subrip',
  ]);
});

test('names a pair that one of the two sections lacks', () => {
  assert.deepEqual(compareSections(FILE, readSpecificationMap(MAP)), []);
  const lacking = MAP.replace('| `webm-container-guidelines` | `detect/rules/ebml.rs` |\n', '').replace(
    '| `rfc8794` | `detect/rules/ebml.rs` |',
    '| `rfc8794` | `detect/rules/ebml.rs`, `detect/held.rs` |',
  );
  assert.deepEqual(compareSections(FILE, readSpecificationMap(lacking)), [
    'spec-map.md: webm-container-guidelines → detect/rules/ebml.rs: section 3 lacks the pair of section 2',
    'spec-map.md: rfc8794 → detect/held.rs: section 2 lacks the pair of section 3',
  ]);
});

test('names an exception that section 4 lacks and one that G1.5 did not approve', () => {
  assert.deepEqual(compareExceptions(FILE, ['loc-subrip', 'w3c-webvtt'], ['loc-subrip', 'tausoft-tta']), [
    'spec-map.md: tausoft-tta: approved at G1.5, and section 4 does not list it',
    'spec-map.md: w3c-webvtt: section 4 lists it, and G1.5 did not approve it',
  ]);
});

test('checks a repository: a missing map, then one that agrees with its modules and manifests', () => {
  const root = mkdtempSync(join(tmpdir(), 'spec-map-'));
  try {
    const modules = ['crates/cc-media-probe/src/detect/held.rs', 'crates/cc-media-probe/src/detect/rules/ebml.rs'];
    const map = join('docs', 'guide', FILE);
    assert.deepEqual(checkSpecificationMap(root, modules), [`${map}: the specification map is missing`]);
    mkdirSync(join(root, 'docs', 'guide'), { recursive: true });
    mkdirSync(join(root, 'docs', 'specs', 'rfc'), { recursive: true });
    writeFileSync(join(root, 'docs', 'guide', FILE), MAP);
    const columns = [
      'identifier', 'folder', 'title', 'publisher', 'edition', 'landing_url', 'artifact_url', 'immutable_reference',
      'content_type', 'availability', 'retrieval', 'applies_to', 'class', 'sha256', 'retrieved', 'approved',
    ];
    const cells = (identifier: string, approved: string) =>
      columns.map((column) => (column === 'identifier' ? identifier : column === 'approved' ? approved : ''));
    const row = (identifier: string, approved: string) => cells(identifier, approved).join('\t');
    const manifest = [columns.join('\t'), row('loc-subrip', 'G1.5'), row('webm-container-guidelines', 'G1.4')];
    writeFileSync(join(root, 'docs', 'specs', 'manifest.tsv'), `${manifest.join('\n')}\n`);
    writeFileSync(
      join(root, 'docs', 'specs', 'rfc', 'manifest.tsv'),
      'number\ttitle\tstatus\turl\tsha256\tretrieved\trole\n8794\tEBML\tStandards Track\t\t\t\t\n',
    );
    assert.deepEqual(checkSpecificationMap(root, modules), []);
    assert.deepEqual(checkSpecificationMap(root, modules.slice(0, 1)), [
      `${map}: detect/rules/ebml.rs: names no module of the library`,
    ]);
    // the review of G3.6's items: a source's name without its code span, which the check passed over
    const unknown = 'nonexistent-ebml-document, `rfc8794`, `webm-container-guidelines`';
    writeFileSync(join(root, 'docs', 'guide', FILE), MAP.replace('| `rfc8794`, `webm-container-guidelines` |', `| ${unknown} |`));
    assert.deepEqual(checkSpecificationMap(root, modules), [
      `${map}: ${unknown}: is neither "None" nor a list of code spans separated by commas`,
    ]);
    // the second review of G3.6's items: a row of section 3 that lists no module, which the check passed over
    const unfollowed = MAP.replace('| `rfc8794` | `detect/rules/ebml.rs` |', '| `rfc8794` | `detect/rules/ebml.rs` |\n| `rfc8259` | None |');
    writeFileSync(join(root, 'docs', 'guide', FILE), unfollowed);
    writeFileSync(
      join(root, 'docs', 'specs', 'rfc', 'manifest.tsv'),
      'number\ttitle\tstatus\turl\tsha256\tretrieved\trole\n8794\tEBML\tStandards Track\t\t\t\t\n8259\tJSON\tStandards Track\t\t\t\t\n',
    );
    assert.deepEqual(checkSpecificationMap(root, modules), [
      `${map}: rfc8259: lists no module, and every row of section 3 lists at least one`,
    ]);
    // a missing manifest of the documents, which the check of the documents names, leaves the rest of the map checked
    writeFileSync(join(root, 'docs', 'guide', FILE), MAP);
    rmSync(join(root, 'docs', 'specs', 'manifest.tsv'));
    assert.deepEqual(checkSpecificationMap(root, modules), [
      `${map}: names no document of the manifests: webm-container-guidelines`,
      `${map}: names no document of the manifests: loc-subrip`,
    ]);
    assert.deepEqual(checkDocumentManifest(root), [`${join('docs', 'specs', 'manifest.tsv')}: the manifest is missing`]);
  } finally {
    rmSync(root, { recursive: true, force: true });
  }
});
