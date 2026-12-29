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

// Commands, files and messages of the package-contents check, and the format of a package's archive.

/** Lists the files of a package without packaging it; uncommitted changes are allowed, since the check runs before
 * a commit. */
export const PACKAGE_LIST_ARGUMENTS = ['package', '--quiet', '--list', '--allow-dirty', '--locked', '--package'];
/** The directory of the expected file lists, by component. */
export const EXPECTED_LIST_DIRECTORY = ['crates', 'cc-media-probe-checks', 'data'];
/** The file name of an expected list: this prefix, the package, the extension. */
export const EXPECTED_LIST_PREFIX = 'package-';
/** The extension of an expected list. */
export const EXPECTED_LIST_EXTENSION = '.txt';
/** Files that a crate directory holds as byte-identical copies of the root files, by component. */
export const COPIED_FILES = [
  { copy: ['crates', 'cc-media-probe', 'README.md'], original: ['README.md'] },
  { copy: ['crates', 'cc-media-probe', 'LICENSE'], original: ['LICENSE'] },
  { copy: ['crates', 'cc-media-probe', 'LICENSE-WHATWG'], original: ['LICENSE-WHATWG'] },
  { copy: ['crates', 'cc-media-probe-cli', 'LICENSE'], original: ['LICENSE'] },
];
/** The directory of the build output in which Cargo leaves the archives of packages. */
export const ARCHIVE_DIRECTORY = 'package';
/** The extension of a package's archive. */
export const ARCHIVE_EXTENSION = '.crate';
/** The directory of the build output in which the packages are unpacked. */
export const UNPACKED_DIRECTORY = 'unpacked';
/** Removes a directory with everything in it, or nothing where there is none, and tries again where the system still
 * holds a file of it, as Windows can behind a program that has just ended. */
export const REMOVAL = { recursive: true, force: true, maxRetries: 5 };
/** The bytes of a block of an archive: a header is one, and the data of an entry fills whole ones. */
export const ARCHIVE_BLOCK = 512;
/** Where an entry's header has the name of its file. */
export const ARCHIVE_NAME = { start: 0, length: 100 };
/** Where an entry's header has the size of its data, in octal digits. */
export const ARCHIVE_SIZE = { start: 124, length: 12 };
/** Where an entry's header has its type. */
export const ARCHIVE_TYPE = { start: 156, length: 1 };
/** The base of the numbers in a header. */
export const ARCHIVE_NUMBER_BASE = 8;
/** The types of a regular file, the older one a NUL character. */
export const FILE_TYPES = ['0', '\0'];
/** The type of an entry whose data are the name of the file behind it. */
export const LONG_NAME_TYPE = 'L';
/** Separates the components of a name in an archive. */
export const ARCHIVE_NAME_SEPARATOR = '/';
/** An entry that is neither a file nor a file's name. */
export const UNKNOWN_ENTRY = 'an entry of the package is no regular file';
/** `cargo package --list` failed. */
export const LISTING_FAILED = 'cargo package --list failed';
/** A file in the package that is not expected. */
export const UNEXPECTED_FILE = 'file in the package but not in the expected list';
/** An expected file that is not in the package. */
export const MISSING_FILE = 'expected file missing from the package';
/** A copy that differs from its original. */
export const NOT_A_COPY = 'not a byte-identical copy of';
