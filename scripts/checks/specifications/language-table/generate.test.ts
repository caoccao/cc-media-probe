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

// Tests of a whole run of the language tables' generator in a copy of the manifest, with a code list and a registry
// of its own.

import assert from 'node:assert/strict';
import { spawnSync } from 'node:child_process';
import { createHash } from 'node:crypto';
import { existsSync, mkdirSync, mkdtempSync, readdirSync, readFileSync, rmSync, writeFileSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';

import { generateLanguageTable, tablePaths } from './generate.ts';
import { tablePath, writeJournal } from './journal.ts';

const repository = join(import.meta.dirname, '..', '..', '..', '..');
const manifest = readFileSync(join(repository, 'docs', 'specs', 'manifest.tsv'), 'utf8');
const list = 'fre|fra|fr|French|français\nund|||Undetermined|indéterminée\n';
const registry =
  'File-Date: 2026-11-15\n%%\nType: region\nSubtag: CA\nDescription: Canada\n%%\nType: region\nSubtag: QM..QO\n' +
  'Description: Private use\n%%\nType: region\nSubtag: 419\n%%\nType: language\nSubtag: fr\n';
const codeListFile = ['docs', 'specs', 'files', 'tags-and-registries', 'loc', 'loc-iso-639-2.txt'];
const registryFile = ['docs', 'specs', 'files', 'tags-and-registries', 'iana', 'iana-language-subtag-registry.txt'];
const codeTable = ['crates', 'cc-media-probe', 'src', 'model', 'language', 'iso639'];
const regionTable = ['crates', 'cc-media-probe', 'src', 'model', 'language', 'regions'];

/** The checksum of `text`. */
function checksum(text: string): string {
  return createHash('sha256').update(text).digest('hex');
}

/** A root with the manifest `rows`, whose checksums of the two sources are replaced by those of `stored` and
 * `storedRegistry`, each stored where it is given, and the tables' directories. */
function root(stored: string | undefined, storedRegistry: string | undefined, rows: string = manifest): string {
  const directory = mkdtempSync(join(tmpdir(), 'language-table-'));
  const replaced = rows
    .replace(/^(loc-iso-639-2\t(?:[^\t]*\t){12})[0-9a-f]{64}/mu, `$1${checksum(stored ?? '')}`)
    .replace(/^(iana-language-subtag-registry\t(?:[^\t]*\t){12})[0-9a-f]{64}/mu, `$1${checksum(storedRegistry ?? '')}`);
  for (const [file, text] of [[codeListFile, stored], [registryFile, storedRegistry]] as const) {
    mkdirSync(join(directory, ...file.slice(0, -1)), { recursive: true });
    if (text !== undefined) {
      writeFileSync(join(directory, ...file), text);
    }
  }
  writeFileSync(join(directory, 'docs', 'specs', 'manifest.tsv'), replaced);
  mkdirSync(join(directory, ...codeTable), { recursive: true });
  mkdirSync(join(directory, ...regionTable), { recursive: true });
  return directory;
}

test('writes every file of the tables from the stored code list and registry', () => {
  const directory = root(list, registry);
  try {
    assert.equal(generateLanguageTable(directory), 0);
    const codes = join(directory, ...codeTable);
    assert.match(readFileSync(join(codes, 'codes_through_l.rs'), 'utf8'), /\(\*b"fra", "fr"\),\n {2}\(\*b"fre", "fr"\),\n/u);
    assert.match(readFileSync(join(codes, 'codes_from_m.rs'), 'utf8'), /\(\*b"und", "und"\),\n\];\n$/u);
    assert.match(readFileSync(join(codes, 'terminology_codes.rs'), 'utf8'), /: \[\[u8; 3\]; 1\] = \[\n {2}\*b"fra",\n\];\n$/u);
    assert.match(
      readFileSync(join(directory, ...regionTable, 'region_subtags.rs'), 'utf8'),
      /: \[\[u8; 2\]; 4\] = \[\n {2}\*b"CA", \*b"QM", \*b"QN", \*b"QO",\n\];\n$/u,
    );
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});

test('refuses a source that is missing, changed or malformed, or that the manifest does not name', () => {
  const missing = root(undefined, registry);
  const changed = root(list, registry);
  const malformed = root('fr||fr|French|français\n', registry);
  const unlisted = root(list, registry, manifest.replace(/^loc-iso-639-2\t.*\n/mu, ''));
  const missingRegistry = root(list, undefined);
  const malformedRegistry = root(list, 'Type: region\nSubtag: A1\n');
  const directories = [missing, changed, malformed, unlisted, missingRegistry, malformedRegistry];
  try {
    writeFileSync(join(changed, ...codeListFile), `${list}\n`);
    for (const directory of directories) {
      assert.equal(generateLanguageTable(directory), 1, directory);
    }
  } finally {
    directories.forEach((directory) => rmSync(directory, { recursive: true, force: true }));
  }
});

test('writes nothing from a manifest that names a source twice or has any finding', () => {
  // The review of plan Phase 3, task 10, which found a repeated row of the code list written from.
  const repeated = root(list, registry, manifest.replace(/^(loc-iso-639-2\t.*\n)/mu, '$1$1'));
  const disordered = root(list, registry, manifest.replace(/^(3gpp-ts-26245\t)/mu, 'zzz-last\t'));
  try {
    for (const directory of [repeated, disordered]) {
      assert.equal(generateLanguageTable(directory), 1, directory);
      assert.equal(existsSync(join(directory, ...codeTable, 'codes_through_l.rs')), false);
      assert.equal(existsSync(join(directory, ...regionTable, 'region_subtags.rs')), false);
    }
  } finally {
    [repeated, disordered].forEach((directory) => rmSync(directory, { recursive: true, force: true }));
  }
});

test('writes nothing from a source that gives no entry of a table', () => {
  // The second review of plan Phase 3, task 10, which found a registry of its header alone written as an empty table.
  const headerOnly = root(list, 'File-Date: 2026-11-15\n');
  const noCode = root('', registry);
  const noTerminology = root('eng||en|English|anglais\n', registry);
  const directories = [headerOnly, noCode, noTerminology];
  try {
    for (const directory of directories) {
      assert.equal(generateLanguageTable(directory), 1, directory);
      assert.equal(existsSync(join(directory, ...codeTable, 'codes_through_l.rs')), false);
      assert.equal(existsSync(join(directory, ...regionTable, 'region_subtags.rs')), false);
    }
  } finally {
    directories.forEach((directory) => rmSync(directory, { recursive: true, force: true }));
  }
});

test('keeps every table from before where one of them cannot be written', () => {
  // The second review of plan Phase 3, task 10, which found three tables written and the fourth not.
  const directory = root(list, registry);
  try {
    assert.equal(generateLanguageTable(directory), 0);
    const codes = join(directory, ...codeTable, 'codes_through_l.rs');
    const before = readFileSync(codes, 'utf8');
    const changed = `${list}eng||en|English|anglais\n`;
    const manifestFile = join(directory, 'docs', 'specs', 'manifest.tsv');
    writeFileSync(manifestFile, readFileSync(manifestFile, 'utf8').replace(checksum(list), checksum(changed)));
    writeFileSync(join(directory, ...codeListFile), changed);
    rmSync(join(directory, ...regionTable), { recursive: true, force: true });
    assert.equal(generateLanguageTable(directory), 1);
    assert.equal(readFileSync(codes, 'utf8'), before);
    assert.deepEqual(readdirSync(join(directory, ...codeTable)).sort(), [
      'codes_from_m.rs',
      'codes_through_l.rs',
      'terminology_codes.rs',
    ]);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});

test('writes nothing where a file of the code table would hold no entry', () => {
  // The third review of plan Phase 3, task 10, found the table's second file written empty from a code list of the
  // French row alone, so that `spa` would pass through as `spa`.
  const before = root(list.split('\n')[0] + '\n', registry);
  const after = root('slo|slk|sk|Slovak|slovaque\nund|||Undetermined|indéterminée\n', registry);
  try {
    for (const directory of [before, after]) {
      assert.equal(generateLanguageTable(directory), 1, directory);
      assert.equal(existsSync(join(directory, ...codeTable, 'codes_through_l.rs')), false);
      assert.equal(existsSync(join(directory, ...codeTable, 'codes_from_m.rs')), false);
    }
  } finally {
    [before, after].forEach((directory) => rmSync(directory, { recursive: true, force: true }));
  }
});

test('reports a manifest or a source that cannot be read as a problem, with its path', () => {
  // The third review of plan Phase 3, task 10, found a missing manifest and an unreadable source thrown.
  const noManifest = root(list, registry);
  const unreadable = root(list, registry);
  try {
    rmSync(join(noManifest, 'docs', 'specs', 'manifest.tsv'));
    rmSync(join(unreadable, ...codeListFile));
    mkdirSync(join(unreadable, ...codeListFile));
    for (const directory of [noManifest, unreadable]) {
      assert.equal(generateLanguageTable(directory), 1, directory);
      assert.equal(existsSync(join(directory, ...regionTable, 'region_subtags.rs')), false);
    }
  } finally {
    [noManifest, unreadable].forEach((directory) => rmSync(directory, { recursive: true, force: true }));
  }
});

test("restores an interrupted run's tables before it reads the manifest, which it then cannot", () => {
  // The fourth review of plan Phase 3, task 10, found a run with a missing manifest leaving an interrupted run's mixed
  // tables as they were.
  const directory = root(list, registry);
  try {
    assert.equal(generateLanguageTable(directory), 0);
    const tables = tablePaths();
    const before = tables.map((table) => readFileSync(join(directory, ...table), 'utf8'));
    const lock = join(directory, 'target', 'language-table-lock');
    mkdirSync(lock, { recursive: true });
    const ended = spawnSync(process.execPath, ['--version']).pid;
    writeFileSync(join(lock, `owner.${String(ended)}.0123456789ab`), '');
    const [first] = writeJournal(
      directory,
      lock,
      tables.map((table) => ({ table, text: 'new' })),
    );
    assert.ok(first !== undefined);
    writeFileSync(tablePath(directory, first), 'new');
    rmSync(join(directory, 'docs', 'specs', 'manifest.tsv'));
    assert.equal(generateLanguageTable(directory), 1);
    assert.deepEqual(
      tables.map((table) => readFileSync(join(directory, ...table), 'utf8')),
      before,
    );
    assert.equal(existsSync(lock), false);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
});
