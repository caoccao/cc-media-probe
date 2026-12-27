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

//! The names and the representations of the targets of the subtitle codecs and of the image headers of attached
//! pictures (plan Phase 4, task 10).

use crate::codecs::subtitle::dvb_subtitle::{Format as DvbSubtitle, Framed, Pages};
use crate::codecs::subtitle::pgs;

/// The name of the 3GPP timed text target (plan Phase 4, task 10).
pub const THREE_GPP_TIMED_TEXT: &str = "three_gpp_timed_text";
/// A sample description from `displayFlags`.
pub const TIMED_TEXT_DESCRIPTION: u8 = 0;
/// The representations of the 3GPP timed text target.
pub const TIMED_TEXT_FORMS: &[(&str, u8)] = &[("timed_text_sample_description", TIMED_TEXT_DESCRIPTION)];
/// The name of the WebVTT codec's target, with `_codec` since the format has the name of the codec (section 6.1).
pub const WEBVTT_CODEC: &str = "webvtt_codec";
/// A WebVTT header text that a container carries.
pub const WEBVTT_HEADER_TEXT: u8 = 0;
/// The representations of the WebVTT codec's target.
pub const WEBVTT_FORMS: &[(&str, u8)] = &[("webvtt_header_text", WEBVTT_HEADER_TEXT)];
/// The name of the VobSub codec's target, named as WebVTT's is.
pub const VOBSUB_CODEC: &str = "vobsub_codec";
/// A VobSub index text in Matroska's private data.
pub const VOBSUB_INDEX_TEXT: u8 = 0;
/// The representations of the VobSub codec's target.
pub const VOBSUB_FORMS: &[(&str, u8)] = &[("vobsub_index_text", VOBSUB_INDEX_TEXT)];
/// The name of the PGS codec's target, named as WebVTT's is.
pub const PGS_CODEC: &str = "pgs_codec";
/// PGS segments from their type, as a Matroska block holds them.
pub const PGS_SEGMENTS: u8 = 0;
/// PGS segments from their magic number, as a file holds them.
pub const PGS_FILE_SEGMENTS: u8 = 1;
/// The representations of the PGS codec's target.
pub const PGS_FORMS: &[(&str, u8)] = &[("pgs_segments", PGS_SEGMENTS), ("pgs_file_segments", PGS_FILE_SEGMENTS)];
/// The representation of each code of the PGS codec's target.
pub(crate) const PGS_ROUTES: &[(u8, pgs::Format)] = &[
  (PGS_SEGMENTS, pgs::Format::Segments),
  (PGS_FILE_SEGMENTS, pgs::Format::File),
];
/// The name of the DVB subtitle target.
pub const DVB_SUBTITLE: &str = "dvb_subtitle";
/// DVB subtitle segments, as a Matroska block holds them, of a service whose pages the container does not name.
pub const DVB_SEGMENTS: u8 = 0;
/// The data field of a transport stream's PES packet, of a service whose pages the container does not name.
pub const DVB_DATA_FIELD: u8 = 1;
/// Segments of the service of `DVB_PAGES`.
pub const DVB_PAGED_SEGMENTS: u8 = 2;
/// The pages of the service of `DVB_PAGED_SEGMENTS`.
pub(crate) const DVB_PAGES: Pages = Pages {
  composition: 1,
  ancillary: 2,
};
/// The representations of the DVB subtitle target.
pub const DVB_SUBTITLE_FORMS: &[(&str, u8)] = &[
  ("dvb_subtitle_segments", DVB_SEGMENTS),
  ("dvb_subtitle_data_field", DVB_DATA_FIELD),
  ("dvb_subtitle_segments_of_page_one", DVB_PAGED_SEGMENTS),
];
/// The representation of each code of the DVB subtitle target.
pub(crate) const DVB_SUBTITLE_ROUTES: &[(u8, DvbSubtitle)] = &[
  (
    DVB_SEGMENTS,
    DvbSubtitle {
      framed: Framed::Segments,
      pages: None,
    },
  ),
  (
    DVB_DATA_FIELD,
    DvbSubtitle {
      framed: Framed::DataField,
      pages: None,
    },
  ),
  (
    DVB_PAGED_SEGMENTS,
    DvbSubtitle {
      framed: Framed::Segments,
      pages: Some(DVB_PAGES),
    },
  ),
];
/// The name of the target of the image headers of attached pictures.
pub const IMAGE_HEADER: &str = "image_header";
/// A picture of which the file declares nothing.
pub const UNDECLARED_IMAGE: u8 = 0;
/// A picture that the file declares as `DECLARED_MEDIA_TYPE`, of a stated width.
pub const DECLARED_IMAGE: u8 = 1;
/// The media type of a `DECLARED_IMAGE`.
pub(crate) const DECLARED_MEDIA_TYPE: &str = "image/png";
/// The representations of the image header target.
pub const IMAGE_FORMS: &[(&str, u8)] = &[
  ("undeclared_image", UNDECLARED_IMAGE),
  ("image_declared_as_png", DECLARED_IMAGE),
];
