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

//! ETSI EN 300 743 V1.6.1, sections 5.1.3, 6.2 and 7.2: the values and lengths of the segments of DVB subtitles that
//! the reader and the mapping give meaning to, the continuation charge of the reader, and the findings of the mapping.

use crate::codecs::CodecFinding;

/// The continuation charge of the DVB subtitle reader (plan section 7.4): its fields and the place of its walk.
pub(super) const CHARGE: usize = 88;
/// `data_identifier` of a PES packet's data field (section 6.2).
pub(super) const DATA_IDENTIFIER: u8 = 0x20;
/// `subtitle_stream_id` of a PES packet's data field (section 6.2).
pub(super) const SUBTITLE_STREAM_IDENTIFIER: u8 = 0x00;
/// `end_of_PES_data_field_marker` (section 6.2), which no segment begins with.
pub(super) const END_OF_DATA_FIELD: u8 = 0xff;
/// `sync_byte`, '0000 1111' (section 7.2.0.1).
pub(super) const SYNCHRONIZATION_BYTE: u8 = 0x0f;
/// `segment_type` of the page composition segment (table 7).
pub(super) const PAGE_COMPOSITION: u8 = 0x10;
/// `segment_type` of the display definition segment (table 7).
pub(super) const DISPLAY_DEFINITION: u8 = 0x14;
/// `segment_type` of the end of display set segment (table 7).
pub(super) const END_OF_DISPLAY_SET: u8 = 0x80;
/// The bytes of a display definition segment's data without a window (table 8).
pub(super) const DEFINITION_LENGTH: usize = 5;
/// The bytes of a display definition segment's data with its window (table 8).
pub(super) const WINDOWED_DEFINITION_LENGTH: usize = 13;
/// The bytes of a page composition segment's data before its regions (table 9).
pub(super) const COMPOSITION_LENGTH: usize = 2;
/// The bit of `display_window_flag`, after the 4 bits of `dds_version_number` (table 8).
pub(super) const WINDOW_FLAG: u8 = 0x08;
/// The place of the version number in the byte that it begins (tables 8 and 9).
pub(super) const VERSION_SHIFT: u32 = 4;
/// The place of `page_state` in its byte, before 2 reserved bits (table 9).
pub(super) const PAGE_STATE_SHIFT: u32 = 2;
/// The bits of `page_state` once it is in place (table 9).
pub(super) const PAGE_STATE_MASK: u8 = 0b11;
/// `page_state` "Reserved for future use" (table 10).
pub(super) const RESERVED_PAGE_STATE: u8 = 0b11;
/// The largest `display_width` and `display_height`, "in the region 0..4095" (section 7.2.1).
pub(super) const LARGEST_DISPLAY: u16 = 4_095;
/// The display that a service without a display definition segment assumes, "720 by 576 pixels" (section 5.1.3).
pub(super) const DEFAULT_DISPLAY: (u64, u64) = (720, 576);

/// A display larger than its field allows.
pub(super) const DISPLAY_SIZE: CodecFinding = CodecFinding::Warning(
  "dvb_subtitle.display_size",
  "the DVB display definition's width or height is above 4095, so it gives no canvas",
);
/// A window that ends before it starts, or past the display.
pub(super) const DISPLAY_WINDOW: CodecFinding = CodecFinding::Warning(
  "dvb_subtitle.display_window",
  "the DVB display definition's window does not lie within its display",
);
/// The reserved page state.
pub(super) const PAGE_STATE: CodecFinding = CodecFinding::Warning(
  "dvb_subtitle.page_state",
  "the DVB page composition's page state is reserved",
);
