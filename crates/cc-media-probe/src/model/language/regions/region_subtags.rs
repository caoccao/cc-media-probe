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

//! The two-letter region subtags of the IANA Language Subtag Registry (RFC 5646 section 2.2.4), in uppercase, with
//! its ranges of private-use subtags written out and its deprecated subtags kept. A legacy Matroska country is one
//! of them (RFC 9559 section 13), as the maintainer chose at the review of plan Phase 3, task 10.
//!
//! Written by `node scripts/generate-language-table.ts` from `iana-language-subtag-registry`, of the edition
//! "Living; archive capture of 2026-11-15", whose SHA-256 checksum is
//! `755fad43283be7b41ebe3c89ad054b6eaf928f404f9c0edb74799e0eab74beb1`. Do not edit it.

/// The codes of two letters, in ascending order.
pub const REGION_SUBTAGS: [[u8; 2]; 312] = [
  *b"AA", *b"AC", *b"AD", *b"AE", *b"AF", *b"AG", *b"AI", *b"AL", *b"AM", *b"AN", *b"AO", *b"AQ", *b"AR", *b"AS",
  *b"AT", *b"AU", *b"AW", *b"AX", *b"AZ", *b"BA", *b"BB", *b"BD", *b"BE", *b"BF", *b"BG", *b"BH", *b"BI", *b"BJ",
  *b"BL", *b"BM", *b"BN", *b"BO", *b"BQ", *b"BR", *b"BS", *b"BT", *b"BU", *b"BV", *b"BW", *b"BY", *b"BZ", *b"CA",
  *b"CC", *b"CD", *b"CF", *b"CG", *b"CH", *b"CI", *b"CK", *b"CL", *b"CM", *b"CN", *b"CO", *b"CP", *b"CQ", *b"CR",
  *b"CS", *b"CU", *b"CV", *b"CW", *b"CX", *b"CY", *b"CZ", *b"DD", *b"DE", *b"DG", *b"DJ", *b"DK", *b"DM", *b"DO",
  *b"DZ", *b"EA", *b"EC", *b"EE", *b"EG", *b"EH", *b"ER", *b"ES", *b"ET", *b"EU", *b"EZ", *b"FI", *b"FJ", *b"FK",
  *b"FM", *b"FO", *b"FR", *b"FX", *b"GA", *b"GB", *b"GD", *b"GE", *b"GF", *b"GG", *b"GH", *b"GI", *b"GL", *b"GM",
  *b"GN", *b"GP", *b"GQ", *b"GR", *b"GS", *b"GT", *b"GU", *b"GW", *b"GY", *b"HK", *b"HM", *b"HN", *b"HR", *b"HT",
  *b"HU", *b"IC", *b"ID", *b"IE", *b"IL", *b"IM", *b"IN", *b"IO", *b"IQ", *b"IR", *b"IS", *b"IT", *b"JE", *b"JM",
  *b"JO", *b"JP", *b"KE", *b"KG", *b"KH", *b"KI", *b"KM", *b"KN", *b"KP", *b"KR", *b"KW", *b"KY", *b"KZ", *b"LA",
  *b"LB", *b"LC", *b"LI", *b"LK", *b"LR", *b"LS", *b"LT", *b"LU", *b"LV", *b"LY", *b"MA", *b"MC", *b"MD", *b"ME",
  *b"MF", *b"MG", *b"MH", *b"MK", *b"ML", *b"MM", *b"MN", *b"MO", *b"MP", *b"MQ", *b"MR", *b"MS", *b"MT", *b"MU",
  *b"MV", *b"MW", *b"MX", *b"MY", *b"MZ", *b"NA", *b"NC", *b"NE", *b"NF", *b"NG", *b"NI", *b"NL", *b"NO", *b"NP",
  *b"NR", *b"NT", *b"NU", *b"NZ", *b"OM", *b"PA", *b"PE", *b"PF", *b"PG", *b"PH", *b"PK", *b"PL", *b"PM", *b"PN",
  *b"PR", *b"PS", *b"PT", *b"PW", *b"PY", *b"QA", *b"QM", *b"QN", *b"QO", *b"QP", *b"QQ", *b"QR", *b"QS", *b"QT",
  *b"QU", *b"QV", *b"QW", *b"QX", *b"QY", *b"QZ", *b"RE", *b"RO", *b"RS", *b"RU", *b"RW", *b"SA", *b"SB", *b"SC",
  *b"SD", *b"SE", *b"SG", *b"SH", *b"SI", *b"SJ", *b"SK", *b"SL", *b"SM", *b"SN", *b"SO", *b"SR", *b"SS", *b"ST",
  *b"SU", *b"SV", *b"SX", *b"SY", *b"SZ", *b"TA", *b"TC", *b"TD", *b"TF", *b"TG", *b"TH", *b"TJ", *b"TK", *b"TL",
  *b"TM", *b"TN", *b"TO", *b"TP", *b"TR", *b"TT", *b"TV", *b"TW", *b"TZ", *b"UA", *b"UG", *b"UM", *b"UN", *b"US",
  *b"UY", *b"UZ", *b"VA", *b"VC", *b"VE", *b"VG", *b"VI", *b"VN", *b"VU", *b"WF", *b"WS", *b"XA", *b"XB", *b"XC",
  *b"XD", *b"XE", *b"XF", *b"XG", *b"XH", *b"XI", *b"XJ", *b"XK", *b"XL", *b"XM", *b"XN", *b"XO", *b"XP", *b"XQ",
  *b"XR", *b"XS", *b"XT", *b"XU", *b"XV", *b"XW", *b"XX", *b"XY", *b"XZ", *b"YD", *b"YE", *b"YT", *b"YU", *b"ZA",
  *b"ZM", *b"ZR", *b"ZW", *b"ZZ",
];
