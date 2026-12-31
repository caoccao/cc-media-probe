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

//! Normalized fields recoverable from a retained codec header (JSON guide sections 7.1, 7.4 and 7.5).
//! The stream checks eligibility and exact values separately. Each codec shares its mapping with the probe.

use super::CodecDetails;
use crate::model::{BitDepth, ChromaFormat, FieldOrder, Provenance, ScanType, Stream, VideoInformation};

/// These video headers give a common precision. An absent normalized pair makes no claim.
#[derive(Default)]
struct VideoEvidence {
  depth: Option<u64>,
  chroma: Option<ChromaFormat>,
  scan: Option<(ScanType, Option<FieldOrder>)>,
  alpha: Option<bool>,
}

impl CodecDetails {
  /// Test a claim only where this version knows the header layout and the field's source.
  pub(crate) fn fields_fit(&self, stream: &Stream) -> bool {
    if let Some(video) = stream.video() {
      return self.video_evidence().is_none_or(|evidence| evidence.agrees(video));
    }
    if let (Self::Pcm(header), Some(audio)) = (self, stream.audio()) {
      if bitstream(audio.immersive_provenance()) {
        return false;
      }
      if bitstream(audio.sample_format_provenance()) {
        use crate::model::{ByteOrder, SampleEncoding};
        let Some(format) = audio.sample_format() else {
          return false;
        };
        if matches!(format.encoding(), SampleEncoding::Unrecognized(_)) {
          return true;
        }
        return header.sample_format().is_some_and(|expected| {
          format.encoding() == expected.encoding()
            && format.is_signed() == expected.is_signed()
            && (matches!(format.byte_order(), Some(ByteOrder::Unrecognized(_)))
              || format.byte_order() == expected.byte_order())
        });
      }
    }
    true
  }

  /// Derive only the fields supported by this prefix, including a cut in the middle of a record.
  fn video_evidence(&self) -> Option<VideoEvidence> {
    let mut fields = VideoEvidence::default();
    match self {
      Self::Ffv1(header) => {
        let parameters = header.parameters();
        fields.depth = parameters.depth();
        fields.chroma = parameters.chroma().ok().flatten();
        fields.alpha = parameters.alpha();
      }
      Self::Vp9(header) => {
        (fields.depth, fields.chroma) = header.frame_sampling();
      }
      Self::Vp8(header) => {
        if header.version().is_some() || header.configuration().is_some() {
          fields.depth = Some(u64::from(super::vp9::constants::EIGHT_BITS));
          fields.chroma = Some(ChromaFormat::Chroma420);
        }
      }
      Self::MotionJpeg(header) => {
        if let Some(marker) = header.frame_marker() {
          let process = super::motion_jpeg::sampling::process(marker);
          fields.depth = header.sample_precision().and_then(|precision| process.depth(precision));
          fields.chroma = header.sampling();
        }
      }
      Self::ProRes(header) => {
        let frame = header.frame();
        fields.chroma = frame.chroma();
        fields.scan = frame.scan();
        fields.alpha = frame.alpha();
      }
      _ => return None,
    }
    Some(fields)
  }
}

/// Unknown origins do not claim a bitstream value (JSON guide section 6.1).
fn bitstream(origin: Option<&Provenance>) -> bool {
  matches!(origin, Some(Provenance::Bitstream))
}

impl VideoEvidence {
  /// Compare the scan and field order separately. A container declaration can supply just one.
  fn agrees(&self, video: &VideoInformation) -> bool {
    let scan = self.scan.as_ref();
    (!bitstream(video.bit_depth_provenance()) || video.bit_depth().is_some_and(|bits| self.depth_matches(bits)))
      && (!bitstream(video.chroma_format_provenance())
        || matches!(video.chroma_format(), Some(ChromaFormat::Unrecognized(_)))
        || video.chroma_format() == self.chroma.as_ref())
      && (!bitstream(video.scan_type_provenance())
        || matches!(video.scan_type(), Some(ScanType::Unrecognized(_)))
        || video.scan_type() == scan.map(|(kind, _)| kind))
      && (!bitstream(video.field_order_provenance())
        || matches!(video.field_order(), Some(FieldOrder::Unrecognized(_)))
        || video.field_order() == scan.and_then(|(_, order)| order.as_ref()))
      && video.embedded_alpha().is_none_or(|present| self.alpha == Some(present))
  }

  fn depth_matches(&self, bits: &BitDepth) -> bool {
    self.depth.is_some_and(|expected| {
      (bits.common().is_some() || !bits.components().is_empty())
        && bits.common().is_none_or(|common| common == expected)
        && bits.components().iter().all(|component| component.bits() == expected)
    })
  }
}
