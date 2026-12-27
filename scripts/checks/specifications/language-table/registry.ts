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

// The records of the IANA Language Subtag Registry, and the two-letter region subtags that they give (RFC 5646 section
// 3.1): each region record's subtag, or each subtag of its range, which the registry writes as its first and last
// subtags joined by `..`. Records are separated by a line of `%%`; a field is its name, a colon with any spaces around
// it, and its body, which goes on to more lines that start with a space (RFC 5646 section 3.1.1). As the fourth review
// of plan Phase 3, task 10, asked, which found `Type:region` passed over and a second subtag replacing the first, a
// field's separator may have any spaces, a record that repeats its type or its subtag (RFC 5646 section 3.1.2) is a
// finding, and so is a line that is neither a field, a field's continuation nor a record's separator.

import { LINE_BREAK_PATTERN, LOCATION_SEPARATOR } from '../../constants.ts';
import { EMPTY } from '../constants.ts';
import {
  ALPHABET_LETTERS,
  CONTINUATION_PATTERN,
  DIGIT_REGION_PATTERN,
  FIELD_PATTERN,
  FIRST_LETTER,
  FOLD_SEPARATOR,
  LETTER_REGION_PATTERN,
  MALFORMED_LINE,
  MALFORMED_REGION,
  RECORD_SEPARATOR,
  REGION_RANGE_PATTERN,
  REGION_TYPE,
  REPEATED_FIELD,
  SUBTAG_FIELD,
  TYPE_FIELD,
} from './constants.ts';

/** A field of a record: its name, its body with its continuations, and its line. */
interface RegistryField {
  readonly name: string;
  body: string;
  readonly line: number;
}

/** The two-letter subtags from `first` to `last`, in the order of the alphabet. */
function lettersBetween(first: string, last: string): string[] {
  const base = FIRST_LETTER.charCodeAt(0);
  const position = (subtag: string): number =>
    (subtag.charCodeAt(0) - base) * ALPHABET_LETTERS + (subtag.charCodeAt(1) - base);
  const subtags: string[] = [];
  for (let index = position(first); index <= position(last); index += 1) {
    subtags.push(
      String.fromCharCode(base + Math.floor(index / ALPHABET_LETTERS), base + (index % ALPHABET_LETTERS)),
    );
  }
  return subtags;
}

/** The records of the registry `text`, each the list of its fields, and findings for its lines that are neither a
 * field, a field's continuation nor a record's separator; findings name `file` and the line. */
function registryRecords(file: string, text: string, findings: string[]): RegistryField[][] {
  const records: RegistryField[][] = [[]];
  const lines = text.split(LINE_BREAK_PATTERN);
  lines.forEach((line, index) => {
    const record = records[records.length - 1] ?? [];
    const last = record[record.length - 1];
    const [, name, body = EMPTY] = FIELD_PATTERN.exec(line) ?? [];
    if (line === RECORD_SEPARATOR) {
      records.push([]);
    } else if (name !== undefined) {
      record.push({ name, body: body.trim(), line: index + 1 });
    } else if (last !== undefined && CONTINUATION_PATTERN.test(line)) {
      last.body = [last.body, line.trim()].filter((part) => part !== EMPTY).join(FOLD_SEPARATOR);
    } else if (line !== EMPTY || index < lines.length - 1) {
      findings.push(`${file}${LOCATION_SEPARATOR}${String(index + 1)}: ${MALFORMED_LINE}`);
    }
  });
  return records;
}

/** The two-letter region subtags of the registry `text`, in ascending order, and findings for its malformed lines, its
 * repeated types and subtags, and its malformed region subtags; findings name `file` and the line. */
export function regionSubtags(file: string, text: string): { subtags: string[]; findings: string[] } {
  const subtags = new Set<string>();
  const findings: string[] = [];
  for (const record of registryRecords(file, text, findings)) {
    const [type, ...otherTypes] = record.filter(({ name }) => name === TYPE_FIELD);
    const [subtagField, ...otherSubtags] = record.filter(({ name }) => name === SUBTAG_FIELD);
    for (const { name, line } of [...otherTypes, ...otherSubtags]) {
      findings.push(`${file}${LOCATION_SEPARATOR}${String(line)}: ${REPEATED_FIELD}: ${name}`);
    }
    const subtag = subtagField?.body ?? EMPTY;
    if (type?.body !== REGION_TYPE || DIGIT_REGION_PATTERN.test(subtag)) {
      continue;
    }
    const [, first, last] = REGION_RANGE_PATTERN.exec(subtag) ?? [];
    if (LETTER_REGION_PATTERN.test(subtag)) {
      subtags.add(subtag);
    } else if (first !== undefined && last !== undefined && first <= last) {
      lettersBetween(first, last).forEach((letters) => subtags.add(letters));
    } else {
      const line = subtagField?.line ?? record[0]?.line;
      findings.push(`${file}${LOCATION_SEPARATOR}${String(line)}: ${MALFORMED_REGION}: ${subtag}`);
    }
  }
  return { subtags: [...subtags].sort(), findings };
}
