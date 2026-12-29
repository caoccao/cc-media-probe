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

//! The outcomes of the EBML target, by name (`docs/design/test-kit.md` section 6.3).

/// The walk reached the input's end, between two elements or inside elements of unknown size alone.
pub(super) const WALKED: &str = "walked";
/// The input ended inside an element of a known size, or inside a header.
pub(super) const CUT_SHORT: &str = "cut_short";
/// The walk met damage, past which it went on or not.
pub(super) const DAMAGED: &str = "damaged";
/// The work units ended the walk, or a limit kept it out of an element of unknown size, so that it could not go on.
pub(super) const LIMITED: &str = "limited";
/// The length of the `CRC-32` element's data (RFC 8794, section 11.3.1).
pub(super) const CHECKSUM_LENGTH: usize = 4;
/// The Element ID of the `Segment` (RFC 9559, section 5.1).
pub(super) const SEGMENT: u32 = 0x1853_8067;
/// The Element ID of `Void` (RFC 8794, section 11.3.2).
pub(super) const VOID: u32 = 0xEC;
/// The Element ID of `DocTypeVersion` (RFC 8794, section 11.2.7).
pub(super) const DOCUMENT_TYPE_VERSION: u32 = 0x4287;
/// The Element ID of `DocTypeReadVersion` (RFC 8794, section 11.2.8).
pub(super) const DOCUMENT_TYPE_READ_VERSION: u32 = 0x4285;
/// The Element ID of `DocTypeExtensionName` (RFC 8794, section 11.2.10).
pub(super) const DOCUMENT_TYPE_EXTENSION_NAME: u32 = 0x4283;
/// The Element ID of `EBMLMaxSizeLength` (RFC 8794, section 11.2.5).
pub(super) const MAXIMUM_SIZE_LENGTH: u32 = 0x42F3;
/// More bytes than the walk charges for one name of an extension beside its text.
pub(super) const NAME_ROOM: u64 = 128;
/// More bytes than the walk charges for the elements that it is inside while it reads a header.
pub(super) const WALK_ROOM: u64 = 65_536;
/// The longest size that a document has whose header states none (RFC 8794, section 11.2.5).
pub(super) const DEFAULT_SIZE_LENGTH: u64 = 8;
