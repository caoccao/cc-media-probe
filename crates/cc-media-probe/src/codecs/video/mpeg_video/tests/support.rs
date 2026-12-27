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

//! The parts of MPEG video sequences that the tests join, and the helpers that read them.

use super::super::{Format, MpegVideoHeader, Named};
use crate::codecs::Assembled;
use crate::codecs::reading::{Mapped, read};
use crate::details::{CodecDetails, MpegVideoDetails};

/// The sequence header of 720 by 576 of the fixture `mpeg-video/mpeg2-sequence`, with its start code.
pub(super) const HEADER: [u8; 12] = [0x00, 0x00, 0x01, 0xb3, 0x2d, 0x02, 0x40, 0x33, 0x0e, 0xa6, 0x23, 0x80];
/// The sequence extension of Main profile at Main level, interlaced 4:2:0, with its start code.
pub(super) const EXTENSION: [u8; 10] = [0x00, 0x00, 0x01, 0xb5, 0x14, 0x82, 0x00, 0x01, 0x00, 0x00];
/// A group of pictures' start code and header.
pub(super) const GROUP: [u8; 8] = [0x00, 0x00, 0x01, 0xb8, 0x00, 0x00, 0x00, 0x40];
/// A picture's start code.
pub(super) const PICTURE: [u8; 4] = [0x00, 0x00, 0x01, 0x00];

pub(super) fn codes(mapped: &Mapped) -> Vec<&'static str> {
  mapped.findings.iter().map(|finding| finding.description().1).collect()
}

pub(super) fn details(mapped: &Mapped) -> &MpegVideoDetails {
  let CodecDetails::MpegVideo(details) = &mapped.details else {
    panic!("{:?}", mapped.details);
  };
  details
}

/// The parts joined, read as a packet of a video sequence under a container that names `named`.
pub(super) fn sequence(named: Named, parts: &[&[u8]]) -> (Assembled<MpegVideoHeader, ()>, Mapped) {
  read::<MpegVideoHeader>(Format::Sequence(named), &parts.concat())
}
