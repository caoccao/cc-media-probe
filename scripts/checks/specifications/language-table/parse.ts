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

// The rows of the Library of Congress's ISO 639-2 code list, and the entries of the language table that they give:
// each code, bibliographic and terminology, with the primary language subtag of BCP 47 for its language (RFC 5646
// section 2.2.1), and the terminology codes that differ from the bibliographic codes of their languages. The one range
// row that it passes over is `qaa-qtz`, reserved for local use, as the maintainer chose at the fourth review of plan
// Phase 3, task 10, which found a reversed range passed over too; any other range is a malformed row.

import { LINE_BREAK_PATTERN, LOCATION_SEPARATOR } from '../../constants.ts';
import { EMPTY } from '../constants.ts';
import {
  ALPHA_2_PATTERN,
  BYTE_ORDER_MARK,
  CODE_PATTERN,
  FIELD_COUNT,
  FIELD_SEPARATOR,
  MALFORMED_ROW,
  REPEATED_CODE,
  RESERVED_RANGE,
} from './constants.ts';

/** One code of the table, and the primary language subtag of its language. */
export interface TableEntry {
  readonly code: string;
  readonly subtag: string;
}

/** The entries of the code list `text` and its terminology codes, each in ascending order of code, and findings for
 * its malformed rows and its repeated codes; findings name `file` and the line. */
export function tableEntries(
  file: string,
  text: string,
): { entries: TableEntry[]; terminology: string[]; findings: string[] } {
  const entries: TableEntry[] = [];
  const terminology: string[] = [];
  const findings: string[] = [];
  const lines = text.replace(BYTE_ORDER_MARK, EMPTY).split(LINE_BREAK_PATTERN);
  lines.forEach((line, index) => {
    const location = file + LOCATION_SEPARATOR + String(index + 1);
    if (line === EMPTY) {
      return;
    }
    const [bibliographic = EMPTY, terminologyCode = EMPTY, alpha2 = EMPTY] = line.split(FIELD_SEPARATOR);
    const fields = line.split(FIELD_SEPARATOR).length;
    if (fields === FIELD_COUNT && bibliographic === RESERVED_RANGE && terminologyCode === EMPTY && alpha2 === EMPTY) {
      return;
    }
    const wellFormed =
      fields === FIELD_COUNT &&
      CODE_PATTERN.test(bibliographic) &&
      (terminologyCode === EMPTY || CODE_PATTERN.test(terminologyCode)) &&
      (alpha2 === EMPTY || ALPHA_2_PATTERN.test(alpha2));
    if (!wellFormed) {
      findings.push(`${location}: ${MALFORMED_ROW}`);
      return;
    }
    const subtag = alpha2 || terminologyCode || bibliographic;
    if (terminologyCode !== EMPTY) {
      terminology.push(terminologyCode);
    }
    for (const code of terminologyCode === EMPTY ? [bibliographic] : [bibliographic, terminologyCode]) {
      if (entries.some((entry) => entry.code === code)) {
        findings.push(`${location}: ${REPEATED_CODE}: ${code}`);
      } else {
        entries.push({ code, subtag });
      }
    }
  });
  entries.sort((first, second) => (first.code < second.code ? -1 : 1));
  terminology.sort();
  return { entries, terminology, findings };
}
