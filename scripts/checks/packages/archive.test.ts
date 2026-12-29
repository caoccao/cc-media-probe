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

// Tests of the unpacking of a package.

import assert from 'node:assert/strict';
import { mkdtempSync, readFileSync, rmSync } from 'node:fs';
import { tmpdir } from 'node:os';
import { join } from 'node:path';
import { test } from 'node:test';
import { gzipSync } from 'node:zlib';

import { unpack } from './archive.ts';

/** An entry of `type` with this name and data, its header and its data each filled up to a block. */
function entry(name: string, data: string, type = '0'): Buffer {
  const header = Buffer.alloc(512);
  header.write(name, 0);
  header.write(`${data.length.toString(8).padStart(11, '0')}\0`, 124);
  header.write(type, 156);
  return Buffer.concat([header, Buffer.from(data), Buffer.alloc((512 - (data.length % 512)) % 512)]);
}

/** What `entries` unpack to: the names, and what each file holds. */
function unpacked(entries: readonly Buffer[]): string[][] {
  const directory = mkdtempSync(join(tmpdir(), 'archive-'));
  try {
    const names = unpack(gzipSync(Buffer.concat([...entries, Buffer.alloc(1024)])), directory);
    return names.map((name) => [name, readFileSync(join(directory, ...name.split('/')), 'utf8')]);
  } finally {
    rmSync(directory, { recursive: true, force: true });
  }
}

test('writes each file under its name', () => {
  const files = [
    ['crate-0.1.0/Cargo.toml', '[package]\n'],
    ['crate-0.1.0/src/lib.rs', 'x'.repeat(1300)],
    ['crate-0.1.0/src/empty.rs', ''],
    ['crate-0.1.0/src/whole.rs', 'y'.repeat(512)],
  ];
  assert.deepEqual(unpacked(files.map(([name = '', data = '']) => entry(name, data))), files);
});

test('takes a long name from the entry ahead of the file', () => {
  const name = `crate-0.1.0/${'long/'.repeat(30)}file.rs`;
  const entries = [
    entry('././@LongLink', `${name}\0`, 'L'),
    entry(name.slice(0, 100), 'long'),
    entry('crate-0.1.0/short.rs', 'short'),
  ];
  assert.deepEqual(unpacked(entries), [
    [name, 'long'],
    ['crate-0.1.0/short.rs', 'short'],
  ]);
});

test('refuses an entry that is no file', () => {
  assert.throws(() => unpacked([entry('crate-0.1.0/link', '', '2')]), /crate-0\.1\.0\/link/u);
});
