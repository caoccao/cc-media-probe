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

// Unpacking the archive that `cargo package` makes, a gzip-compressed tar archive of regular files in the GNU format,
// whose names of more than 100 bytes stand in an entry of their own ahead of the file's.

import { mkdirSync, writeFileSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { gunzipSync } from 'node:zlib';

import { NUL_CHARACTER, TEXT_ENCODING } from '../constants.ts';
import {
  ARCHIVE_BLOCK,
  ARCHIVE_NAME,
  ARCHIVE_NAME_SEPARATOR,
  ARCHIVE_NUMBER_BASE,
  ARCHIVE_SIZE,
  ARCHIVE_TYPE,
  FILE_TYPES,
  LONG_NAME_TYPE,
  UNKNOWN_ENTRY,
} from './constants.ts';

/** A field of an entry's header: where it starts, and how many bytes it has. */
interface Field {
  readonly start: number;
  readonly length: number;
}

/** The text of `field` in `header`, which ends at its first NUL character. */
function text(header: Buffer, field: Field): string {
  const stored = header.toString(TEXT_ENCODING, field.start, field.start + field.length);
  const end = stored.indexOf(NUL_CHARACTER);
  return end < 0 ? stored : stored.slice(0, end);
}

/** Writes each file of the package `archive` below `directory`; returns their names in the archive, in its order. */
export function unpack(archive: Buffer, directory: string): string[] {
  const names: string[] = [];
  const entries = gunzipSync(archive);
  let position = 0;
  let longName: string | undefined;
  while (position + ARCHIVE_BLOCK <= entries.length) {
    const header = entries.subarray(position, position + ARCHIVE_BLOCK);
    const own = text(header, ARCHIVE_NAME);
    if (own.length === 0) {
      // Blocks of NUL characters end the archive.
      break;
    }
    const size = Number.parseInt(text(header, ARCHIVE_SIZE), ARCHIVE_NUMBER_BASE);
    const start = position + ARCHIVE_BLOCK;
    const data = entries.subarray(start, start + size);
    const type = header.toString(TEXT_ENCODING, ARCHIVE_TYPE.start, ARCHIVE_TYPE.start + ARCHIVE_TYPE.length);
    if (type === LONG_NAME_TYPE) {
      longName = text(data, { start: 0, length: size });
    } else if (FILE_TYPES.includes(type)) {
      const name = longName ?? own;
      const path = join(directory, ...name.split(ARCHIVE_NAME_SEPARATOR));
      mkdirSync(dirname(path), { recursive: true });
      writeFileSync(path, data);
      names.push(name);
      longName = undefined;
    } else {
      throw new Error(`${UNKNOWN_ENTRY}: ${own}`);
    }
    position = start + Math.ceil(size / ARCHIVE_BLOCK) * ARCHIVE_BLOCK;
  }
  return names;
}
