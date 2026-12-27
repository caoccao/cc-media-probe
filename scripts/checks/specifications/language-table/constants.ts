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

// The paths, the syntax of the ISO 639-2 code list and of the IANA Language Subtag Registry, and the Rust text of the
// language tables that the generator writes (plan Phase 3, task 10, and its review; field guide section 2, "Language").

/** The manifest's identifier of the code list (`docs/specs/manifest.tsv`). */
export const CODE_LIST_IDENTIFIER = 'loc-iso-639-2';
/** The manifest's identifier of the registry of BCP 47 subtags. */
export const REGISTRY_IDENTIFIER = 'iana-language-subtag-registry';
/** The directory of the code tables' files, relative to the repository root, by component. */
export const TABLE_DIRECTORY = ['crates', 'cc-media-probe', 'src', 'model', 'language', 'iso639'];
/** The directory of the region table's file, relative to the repository root, by component. */
export const REGION_DIRECTORY = ['crates', 'cc-media-probe', 'src', 'model', 'language', 'regions'];
/** The byte order mark that may start the code list. */
export const BYTE_ORDER_MARK = '\uFEFF';
/** Separates the fields of a row of the code list: the bibliographic code, the terminology code, the ISO 639-1 code,
 * and the English and French names. */
export const FIELD_SEPARATOR = '|';
/** The fields of a row of the code list. */
export const FIELD_COUNT = 5;
/** A three-letter code of ISO 639-2. */
export const CODE_PATTERN = /^[a-z]{3}$/u;
/** A two-letter code of ISO 639-1. */
export const ALPHA_2_PATTERN = /^[a-z]{2}$/u;
/** The range of codes reserved for local use, which no single code stands for: the one range row of the code list that
 * the generator passes over, as the maintainer chose at the fourth review of plan Phase 3, task 10, which found any
 * pair of codes, even a reversed one, passed over. Any other range is a malformed row. */
export const RESERVED_RANGE = 'qaa-qtz';
/** The first code of the second file of the table, so that each file stays within the line limit (R31). */
export const SECOND_FILE_START = 'm';

/** The two files of the table, the codes before `SECOND_FILE_START` and the rest: each file's name, its constant, and
 * the words that describe its codes. */
export const TABLE_FILES = [
  { fileName: 'codes_through_l.rs', constant: 'CODES_THROUGH_L', description: 'from `a` to `l`' },
  { fileName: 'codes_from_m.rs', constant: 'CODES_FROM_M', description: 'from `m` to `z`' },
] as const;

/** The file of the terminology codes that differ from their bibliographic codes: its name, its constant, the bytes of
 * each code, and its documentation before the source. */
export const TERMINOLOGY_FILE = {
  fileName: 'terminology_codes.rs',
  constant: 'TERMINOLOGY_CODES',
  width: 3,
  description: 'that differ from the bibliographic codes of their languages',
  documentation: [
    '//! The terminology codes of ISO 639-2 that differ from the bibliographic codes of their languages: the second code',
    '//! of a row of the code list. A legacy Matroska language takes the bibliographic form alone (RFC 9559 section 12),',
    '//! so it refuses these, as the maintainer chose at the review of plan Phase 3, task 10.',
    '//!',
  ],
} as const;
/** The file of the two-letter region subtags of the registry. */
export const REGION_FILE = {
  fileName: 'region_subtags.rs',
  constant: 'REGION_SUBTAGS',
  width: 2,
  description: 'of two letters',
  documentation: [
    '//! The two-letter region subtags of the IANA Language Subtag Registry (RFC 5646 section 2.2.4), in uppercase, with',
    '//! its ranges of private-use subtags written out and its deprecated subtags kept. A legacy Matroska country is one',
    '//! of them (RFC 9559 section 13), as the maintainer chose at the review of plan Phase 3, task 10.',
    '//!',
  ],
} as const;

/** The copyright line of the files that the generator writes. */
export const COPYRIGHT_LINE = '* Copyright (c) 2026-2027. caoccao.com Sam Cao';
/** The lines of the table's documentation before the source. */
export const DOCUMENTATION_LINES = [
  '//! The codes of ISO 639-2, each with the primary language subtag of BCP 47 that names its language',
  '//! (field guide section 2, "Language"): its ISO 639-1 code where it has one, and otherwise its terminology',
  '//! code, or its one code where its bibliographic and terminology codes are the same (RFC 5646 section',
  '//! 2.2.1). Both codes of a language whose two codes differ are listed. The range `qaa-qtz`, reserved for',
  '//! local use, is no code, so it is not.',
  '//!',
];
/** Before the source's identifier in the documentation. */
export const SOURCE_OPENING = '//! Written by `node scripts/generate-language-table.ts` from `';
/** After the source's identifier. */
export const SOURCE_CLOSING = '`, of the edition';
/** Before the source's edition, on its own line. */
export const EDITION_OPENING = '//! "';
/** After the source's edition. */
export const EDITION_CLOSING = '", whose SHA-256 checksum is';
/** Before the checksum, on its own line. */
export const CHECKSUM_LINE_OPENING = '//! `';
/** After the checksum. */
export const CHECKSUM_CLOSING = '`. Do not edit it.';
/** Before the description of the constant's codes. */
export const CONSTANT_DOCUMENTATION_OPENING = '/// The codes ';
/** After the description of the constant's codes. */
export const CONSTANT_DOCUMENTATION_CLOSING = ', in ascending order, with their primary language subtags.';
/** Before the constant's name. */
export const CONSTANT_OPENING = 'pub const ';
/** Before the bytes of each code of a packed constant. */
export const PACKED_TYPE_OPENING = ': [[u8; ';
/** Between the bytes of each code of a packed constant and its length. */
export const PACKED_TYPE_MIDDLE = ']; ';
/** Before a code of a packed constant. */
export const PACKED_OPENING = '*b"';
/** After a code of a packed constant. */
export const PACKED_CLOSING = '",';
/** The indentation of a line of a packed constant. */
export const PACKED_INDENT = '  ';
/** Between the codes on a line of a packed constant. */
export const PACKED_SEPARATOR = ' ';
/** The widest line, which a packed constant fills with as many codes as fit, as rustfmt lays out an array of short
 * items (`rustfmt.toml`). */
export const LINE_WIDTH = 120;
/** Before the words that describe a packed constant's codes. */
export const PACKED_DOCUMENTATION_OPENING = '/// The codes ';
/** After the words that describe a packed constant's codes. */
export const PACKED_DOCUMENTATION_CLOSING = ', in ascending order.';
/** Between the constant's name and its length. */
export const CONSTANT_TYPE = ': [([u8; 3], &str); ';
/** After the constant's length. */
export const CONSTANT_CLOSING = '] = [';
/** Before an entry's code. */
export const ENTRY_OPENING = '  (*b"';
/** Between an entry's code and its subtag. */
export const ENTRY_MIDDLE = '", "';
/** After an entry's subtag. */
export const ENTRY_CLOSING = '"),';
/** The end of the constant. */
export const TABLE_CLOSING = '];';
/** Ends every line of the files. */
export const LINE_END = '\n';

/** Separates the records of the registry, on a line of its own. */
export const RECORD_SEPARATOR = '%%';
/** A field of a record (RFC 5646 section 3.1.1): its name, the separator of a colon with any spaces around it, and its
 * body, as the fourth review of plan Phase 3, task 10, asked, which found `Type:region` passed over. */
export const FIELD_PATTERN = /^([A-Za-z0-9](?:[A-Za-z0-9-]*[A-Za-z0-9])?) *: *(.*)$/u;
/** A line that continues the body of the field before it, which the registry folds over lines (RFC 5646 section
 * 3.1.1). */
export const CONTINUATION_PATTERN = /^ +\S/u;
/** Joins the parts of a folded field's body. */
export const FOLD_SEPARATOR = ' ';
/** The name of a record's field of its type. */
export const TYPE_FIELD = 'Type';
/** The name of a record's field of its subtag. */
export const SUBTAG_FIELD = 'Subtag';
/** The type of a region subtag. */
export const REGION_TYPE = 'region';
/** A region subtag of two letters. */
export const LETTER_REGION_PATTERN = /^[A-Z]{2}$/u;
/** A region subtag of three digits, a UN M.49 code, which a legacy Matroska country never is. */
export const DIGIT_REGION_PATTERN = /^[0-9]{3}$/u;
/** A range of two-letter region subtags, such as the private-use `QM..QZ`, with its first and last subtag. */
export const REGION_RANGE_PATTERN = /^([A-Z]{2})\.\.([A-Z]{2})$/u;
/** The first letter of the alphabet, from which a range of two-letter subtags counts. */
export const FIRST_LETTER = 'A';
/** The letters of the alphabet. */
export const ALPHABET_LETTERS = 26;

/** The message of a source that the manifest does not name. */
export const UNLISTED_SOURCE = 'the manifest has no row for the source';
/** The message of a source that the manifest names twice or more, as the review of plan Phase 3, task 10, asked. */
export const REPEATED_SOURCE = 'the manifest has more than one row for the source';
/** The message of a source that is not stored, with the command that fetches it. */
export const MISSING_SOURCE = 'the source is not stored; fetch it with `node scripts/fetch-specs.ts`';
/** The message of a source whose checksum is not the manifest's. */
export const CHANGED_SOURCE = 'the stored source is not the one whose checksum the manifest records';
/** The message of a region subtag of the registry that is neither two letters, three digits nor a range. */
export const MALFORMED_REGION =
  'a region subtag of the registry is neither two letters, three digits nor a range of letters';
/** The message of a record's field that the record repeats, of the type or the subtag, which RFC 5646 section 3.1.2
 * allows once, as the fourth review of plan Phase 3, task 10, asked, which found a second subtag replacing the first. */
export const REPEATED_FIELD = 'a record of the registry repeats a field that it may hold once';
/** The message of a line of the registry that is neither a field, a field's continuation nor a record's separator. */
export const MALFORMED_LINE = "a line of the registry is neither a field, a field's continuation nor a record's separator";
/** The message of a row of the code list that is malformed. */
export const MALFORMED_ROW =
  'a row of the code list is not a code of three letters, optional codes of ISO 639-2/T and ISO 639-1, and two names';
/** The message of a code that the code list gives twice. */
export const REPEATED_CODE = 'the code list gives a code twice';
/** The message of a code list that gives no code before `SECOND_FILE_START`, which the table's first file holds, as the
 * third review of plan Phase 3, task 10, asked, which found a table's second file written empty. */
export const EMPTY_FIRST_CODES = 'the code list gives no code before "m"';
/** The message of a code list that gives no code from `SECOND_FILE_START` on, which the table's second file holds. */
export const EMPTY_SECOND_CODES = 'the code list gives no code from "m" on';
/** The message of a code list that gives no code of ISO 639-2/T other than its bibliographic code. */
export const EMPTY_TERMINOLOGY = 'the code list gives no code of ISO 639-2/T that differs from its bibliographic code';
/** The message of a registry that gives no two-letter region subtag, as the second review of plan Phase 3, task 10,
 * asked, which found a registry of its header alone written as an empty table. */
export const EMPTY_REGISTRY = 'the registry gives no two-letter region subtag';
/** The message of tables that were not replaced, before the failure. */
export const UNREPLACED_TABLE = 'the language tables were not replaced:';
/** The message of a file of the generator's input that could not be read, after its path. */
export const UNREADABLE_FILE = 'the file could not be read';
/** The message of a lock that a running process holds, before the lock and the process. */
export const HELD_LOCK = "another run of the language tables' generator holds the lock";
/** The message of a run that could not undo every change, whose lock keeps the journal for the next run. */
export const UNDONE_IN_PART = 'the run could not undo every change; the next run undoes the rest from the journal in its lock';
/** The message of an interrupted run that could not be undone in full, whose journal stays in the lock for the next
 * run, as the fourth review of plan Phase 3, task 10, asked, which found a failed recovery's journal set aside. */
export const UNRESTORED_TABLE =
  'the tables of an interrupted run could not all be restored; the next run tries again from the journal in the lock';
/** The message of a journal that names a file that is not one of the tables of this checkout, which no run undoes, as
 * the maintainer chose at the fourth review of plan Phase 3, task 10, which found a copied checkout's recovery
 * writing the tables of the checkout that it was copied from. */
export const UNTRUSTED_JOURNAL =
  'the journal in the lock names a file that is not a table of this checkout; check the tables, then remove the lock';
/** The message of a run that could not remove its lock once it had no more use for it, which the next run takes over;
 * the tables are as the run's other messages say. */
export const LOCK_LEFT = 'the lock could not be removed; the next run takes it over:';
/** The message after the tables of an interrupted run were given their bytes from before. */
export const RECOVERED_TABLE = 'restored the language tables of an interrupted run from its lock:';
/** The message after the table was written. */
export const WRITTEN_TABLE = 'wrote the language tables:';
/** Ends the name of a file's new text, written beside it before it replaces the file. */
export const PREPARED_SUFFIX = '.new';
/** What follows a table's name and the separator in the name of its new text's file: the process, random digits and
 * `PREPARED_SUFFIX`. */
export const PREPARED_PATTERN = /^[1-9][0-9]*\.[0-9a-f]{12}\.new$/u;
/** The lock of a run of the generator, under the repository's root, in the directory that Git ignores, as the maintainer
 * chose at the third review of plan Phase 3, task 10. */
export const LOCK_DIRECTORY = ['target', 'language-table-lock'];
/** Begins the name of a lock's owner file, which the process and random digits of its run follow, as the maintainer
 * chose at the fourth review of plan Phase 3, task 10: a run takes over a lock that an ended run left by renaming
 * this file, which one run alone can do. */
export const OWNER_PREFIX = 'owner';
/** The name of a lock's owner file, with its process. */
export const OWNER_PATTERN = /^owner\.([1-9][0-9]*)\.[0-9a-f]{12}$/u;
/** The largest process number that `process.kill` takes, which wants a 32-bit integer, as the fourth review of plan
 * Phase 3, task 10, asked, which found a larger one taken as a running process. */
export const LARGEST_PROCESS = 0x7fff_ffff;
/** The times that a run tries to take the lock before it refuses: a lock that another run removes or takes over in the
 * meantime is looked at again. */
export const LOCK_ATTEMPTS = 3;
/** The file of a lock that names each table of its run, the file of its new text and its copy from before. */
export const JOURNAL_FILE = 'journal.json';
/** Begins the name of a table's copy from before in a lock. */
export const PREVIOUS_PREFIX = 'previous-';
/** Separates the parts of a unique name: a path, a process and random digits. */
export const UNIQUE_SEPARATOR = '.';
/** The random bytes of a unique name. */
export const UNIQUE_BYTES = 6;
/** The encoding of a unique name's random bytes. */
export const UNIQUE_ENCODING = 'hex';
/** Opens a file only where none is. */
export const EXCLUSIVE_FLAG = 'wx';
/** The code of the error for a process that exists but that this one may not signal. */
export const NOT_PERMITTED = 'EPERM';
/** The code of the error for a file or directory that does not exist. */
export const NO_ENTRY = 'ENOENT';
/** Ends the name of a file that is written whole and then renamed into place. */
export const PARTIAL_SUFFIX = '.partial';
