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

// Messages of the check of the specification map.

/** The map is missing. */
export const MISSING_MAP = 'the specification map is missing';
/** A row named twice. */
export const DUPLICATE_ROW = 'named by two rows';
/** A cell that should name one module, specification or source, and holds something else. */
export const NOT_ONE_NAME = 'is not one code span';
/** A cell that should list specifications or modules, and holds something else. */
export const NOT_A_LIST = 'is neither "None" nor a list of code spans separated by commas';
/** A row of section 3 that lists no module, which the comparison of the two sections passes over. */
export const NO_FOLLOWING_MODULE = 'lists no module, and every row of section 3 lists at least one';
/** A module of the library that no row names. */
export const MISSING_MODULE = 'a module of the library that the map does not name';
/** A row that names no module of the library. */
export const NO_MODULE = 'names no module of the library';
/** A specification that no manifest holds. */
export const UNKNOWN_SPECIFICATION = 'names no document of the manifests:';
/** A pair of section 2 that section 3 lacks. */
export const MISSING_FROM_SPECIFICATIONS = 'section 3 lacks the pair of section 2';
/** A pair of section 3 that section 2 lacks. */
export const MISSING_FROM_MODULES = 'section 2 lacks the pair of section 3';
/** A row of the manifest approved at G1.5 that section 4 does not list. */
export const MISSING_EXCEPTION = 'approved at G1.5, and section 4 does not list it';
/** A row of section 4 that G1.5 did not approve. */
export const NOT_AN_EXCEPTION = 'section 4 lists it, and G1.5 did not approve it';
