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

//! ITU-T T.81, section B.2.2 and Table B.2, with the field guide's section 5.3: the normalized fields of a Motion JPEG
//! image's frame header. Its size, `X` × `Y`, is the coded and the visible size only where the image is shown to be a
//! whole frame, which the OpenDML polarity 0 shows, and `Y` is not 0; otherwise the container's framing gives it, and
//! the image's size stays in the details. The precision is the bit depth, and the sampling factors give the chroma
//! format where the components' roles are established: by the JFIF segment, whose one component is Y and whose three
//! are Y, Cb and Cr (ITU-T T.871 section 6.2), or by the OpenDML segment, whose images "will use YCbCr encoding"
//! (OpenDML section 7.0). JFIF limits the count and precision as well (ITU-T T.871 sections 6.1 and 10.1).
//! A forbidden value gives a warning and no normalized value for that field.

use super::constants::{
  COMPONENT_COUNT, COMPONENT_IDENTIFIER, FIELD_POLARITY, LARGEST_POLARITY, LARGEST_TABLE, QUANTIZATION_TABLE,
  SAMPLE_PRECISION, SAMPLES_PER_LINE, SAMPLING_FACTOR, WHOLE_FRAME,
};
use crate::Limit;
use crate::codecs::jpeg::{COMPONENT_LENGTH, Components, JpegHeader};
use crate::codecs::reading::MapHeader;
use crate::codecs::{CodecFinding, VideoHeader};
use crate::details::motion_jpeg::constants::SAMPLING_FACTORS;
use crate::details::motion_jpeg::sampling::{Process, from_components, process};
use crate::input::Budget;
use crate::model::{ChromaFormat, Size};

impl MapHeader for JpegHeader {
  type Output = VideoHeader;

  fn map(&self, _: bool, findings: &mut Vec<CodecFinding>, budget: Option<&mut Budget>) -> Result<VideoHeader, Limit> {
    Ok(image(self, findings, budget.is_some()))
  }
}

/// The normalized fields of an image's frame header, where `kept`, and its warnings in every case.
fn image(header: &JpegHeader, findings: &mut Vec<CodecFinding>, kept: bool) -> VideoHeader {
  let values = &header.values;
  let Some(marker) = values.frame_marker else {
    return VideoHeader::default();
  };
  let process = process(marker);
  let jfif = values.interchange_format_version.is_some();
  let bit_depth = values.sample_precision.and_then(|precision| {
    let depth = process.depth(precision, jfif);
    if depth.is_none() {
      findings.push(if jfif {
        super::constants::JFIF_SAMPLE_PRECISION
      } else {
        SAMPLE_PRECISION
      });
    }
    depth
  });
  if values.samples_per_line == Some(0) {
    findings.push(SAMPLES_PER_LINE);
  }
  let whole = values.field_polarity.is_some_and(|polarity| polarity == WHOLE_FRAME);
  if values
    .field_polarity
    .is_some_and(|polarity| polarity > LARGEST_POLARITY)
  {
    findings.push(FIELD_POLARITY);
  }
  let size = values
    .samples_per_line
    .zip(values.number_of_lines)
    .filter(|&(width, height)| whole && width != 0 && height != 0)
    .and_then(|(width, height)| Size::new(u64::from(width), u64::from(height)));
  let chroma_format = chroma(
    values.component_count,
    header.components.read(),
    process,
    jfif,
    findings,
  )
  .filter(|_| jfif || values.field_polarity.is_some());
  if !kept {
    return VideoHeader::default();
  }
  VideoHeader {
    coded_size: size,
    visible_size: size,
    bit_depth,
    chroma_format,
    ..VideoHeader::default()
  }
}

/// The chroma format of a frame of `count` components whose specifications read whole are `components`, with the
/// warnings of the values that Table B.2 does not allow: none where any is not allowed or not read, where the frame
/// holds neither one component, Y, nor three, Y, Cb and Cr, or where Y's factors are no multiple of either chroma
/// component's. The specifications are read in place, so that the mapping takes no memory that the budgets do not count
/// (plan section 7.5; the review of revision 206 of plan Phase 4, task 7).
fn chroma(
  count: Option<u8>,
  components: &[[u8; COMPONENT_LENGTH]],
  process: Process,
  jfif: bool,
  findings: &mut Vec<CodecFinding>,
) -> Option<ChromaFormat> {
  let count = count?;
  let mut allowed = true;
  if !process.permits_count(count, jfif) {
    findings.push(if jfif {
      super::constants::JFIF_COMPONENT_COUNT
    } else {
      COMPONENT_COUNT
    });
    allowed = false;
  }
  let factors = |&[_, factors, _]: &[u8; COMPONENT_LENGTH]| Components::factors(factors);
  if components
    .iter()
    .map(factors)
    .any(|(horizontal, vertical)| !SAMPLING_FACTORS.contains(&horizontal) || !SAMPLING_FACTORS.contains(&vertical))
  {
    findings.push(SAMPLING_FACTOR);
    allowed = false;
  }
  let largest = match process {
    // Baseline's limit of two tables is the Huffman tables' (sections F.2.1.4 and F.2.2; the review of revision 208 of
    // plan Phase 4, task 7).
    Process::Baseline | Process::Extended | Process::Progressive => LARGEST_TABLE,
    Process::Lossless | Process::Hierarchical => 0,
  };
  if components.iter().any(|&[_, _, selector]| selector > largest) {
    findings.push(QUANTIZATION_TABLE);
  }
  if components.iter().enumerate().any(|(index, &[identifier, ..])| {
    components
      .iter()
      .skip(index.saturating_add(1))
      .any(|&[other, ..]| other == identifier)
  }) {
    findings.push(COMPONENT_IDENTIFIER);
    allowed = false;
  }
  if !allowed || components.len() != usize::from(count) {
    return None;
  }
  match components {
    [_] => Some(ChromaFormat::Monochrome),
    [luma, blue, red] => from_components(factors(luma), factors(blue), factors(red)),
    _ => None,
  }
}

#[cfg(test)]
mod tests {
  use crate::codecs::reading::read;
  use crate::codecs::video::motion_jpeg::{Format, MotionJpegHeader};
  use crate::details::CodecDetails;

  #[test]
  fn jfif_limits_a_progressive_frame_even_when_the_process_allows_more() {
    // T.871 section 10.1, JFIF 1.02 followed by SOF2 with one to four components.
    for (precision, count, warning) in [
      (8, 1, None),
      (8, 3, None),
      (12, 3, Some("motion_jpeg.sample_precision")),
      (8, 2, Some("motion_jpeg.component_count")),
      (8, 4, Some("motion_jpeg.component_count")),
    ] {
      let mut image = vec![0xff, 0xd8, 0xff, 0xe0, 0, 16];
      image.extend(b"JFIF\0");
      image.extend([1, 2, 0, 0, 1, 0, 1, 0, 0]);
      image.extend([0xff, 0xc2, 0, 8 + count * 3, precision, 0, 16, 0, 16, count]);
      for identifier in 1..=count {
        image.extend([identifier, 0x11, 0]);
      }
      image.extend([0xff, 0xd9]);
      let (_, mapped) = read::<MotionJpegHeader>(Format::Image, &image);
      let CodecDetails::MotionJpeg(header) = &mapped.details else {
        panic!("expected Motion JPEG");
      };
      assert_eq!(header.sample_precision(), Some(precision));
      assert_eq!(header.component_count(), Some(count));
      assert_eq!(mapped.video.bit_depth, (precision == 8).then_some(8));
      assert_eq!(mapped.video.chroma_format.is_some(), matches!(count, 1 | 3));
      let codes = mapped.findings.iter().map(|finding| finding.description().1);
      assert!(codes.eq(warning));
    }
  }
}
