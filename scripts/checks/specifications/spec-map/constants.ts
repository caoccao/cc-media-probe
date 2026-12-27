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

// Paths, headings and table headers of the specification map (plan section 5.5, `docs/guide/spec-map.md`).

/** The specification map, relative to the repository root, by component. */
export const MAP_FILE = ['docs', 'guide', 'spec-map.md'];
/** Where the library's modules are, as Git names files. */
export const LIBRARY_SOURCE = 'crates/cc-media-probe/src/';
/** The areas of the library whose every module the map holds: those of plan section 5.5, and `utilities/`, whose
 * format-specific helpers it requires. */
export const AREAS = [
  'containers/',
  'codecs/',
  'tags/',
  'text/',
  'disc/',
  'detect/',
  'registry/',
  'utilities/',
];
/** The extension of a Rust file. */
export const RUST_EXTENSION = '.rs';
/** A module root, which only declares (R30). */
export const MODULE_ROOT = 'mod.rs';
/** A module's tests. */
export const TESTS_FILE = 'tests.rs';
/** A directory of a module's tests. */
export const TESTS_DIRECTORY = 'tests';
/** Separates the components of the names that Git gives. */
export const NAME_SEPARATOR = '/';
/** The heading of the section of modules. */
export const MODULES_HEADING = '## 2. Modules';
/** The heading of the section of specifications. */
export const SPECIFICATIONS_HEADING = '## 3. Specifications';
/** The heading of the section of the source exceptions. */
export const EXCEPTIONS_HEADING = '## 4. Source exceptions';
/** The start of the heading of a section, which ends the one before it. */
export const SECTION_START = '## ';
/** The header row of a table of modules. */
export const MODULES_HEADER = '| Module | Specifications |';
/** The header row of the table of specifications. */
export const SPECIFICATIONS_HEADER = '| Specification | Modules |';
/** The header row of the table of the source exceptions. */
export const EXCEPTIONS_HEADER = '| Source | What it covers | Decision |';
/** The cell of a module that follows no specification: "None", alone or followed by a colon and what the module is. */
export const NONE_PATTERN = /^None(?:: .+)?$/u;
/** A code span, which names a module or a specification. */
export const CODE_SPAN_PATTERN = /`([^`]+)`/gu;
/** A cell that is one code span and nothing else. */
export const ONE_CODE_SPAN_PATTERN = /^`[^`]+`$/u;
/** Separates the code spans of a cell that lists several. */
export const LIST_SEPARATOR = ', ';
/** The group of the code span's text. */
export const CODE_GROUP = 1;
/** The gate of the source exceptions (plan section 5.5). */
export const EXCEPTION_GATE = 'G1.5';
/** Separates a specification from a module in the pairs that the two sections are compared by. */
export const PAIR_SEPARATOR = ' → ';
