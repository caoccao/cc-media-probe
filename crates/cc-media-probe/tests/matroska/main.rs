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

//! Public outcomes at Matroska and WebM boundaries (RFC 9559 sections 5.1 and 23.2, RFC 8794 section 6.2).

#![cfg(test)]

mod accounts;
mod behind;
#[cfg(feature = "serde")]
mod borders;
mod boundaries;
mod bounds;
mod cases;
mod checksums;
mod copies;
mod elements;
mod evidence;
mod explained;
mod flags;
mod forbidden;
mod form;
mod fragments;
#[cfg(feature = "serde")]
mod given;
mod index;
#[cfg(feature = "serde")]
mod interpretations;
mod interrupted;
#[cfg(feature = "serde")]
mod later_versions;
#[cfg(feature = "serde")]
mod layouts;
mod numbers;
#[cfg(feature = "serde")]
mod occurrences;
mod omitted;
mod overrun;
#[cfg(feature = "serde")]
mod packing;
mod places;
mod profile;
mod raw;
mod recurring;
mod refusals;
mod settled;
#[cfg(feature = "serde")]
mod siblings;
mod sources;
#[cfg(feature = "serde")]
mod spaces;
mod stated;
mod storage;
mod version_notes;
mod warnings;
