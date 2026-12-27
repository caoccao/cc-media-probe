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
//! (OpenDML section 7.0). A value that the frame's coding process does not allow gives no field that it would give,
//! with a warning that names it.

use super::constants::{
  BASELINE, BASELINE_PRECISION, CHROMA_RATIOS, COMPONENT_COUNT, COMPONENT_IDENTIFIER, DCT_PRECISIONS, EXTENDED,
  FIELD_POLARITY, LARGEST_POLARITY, LARGEST_TABLE, LOSSLESS, LOSSLESS_PRECISIONS, MOST_PROGRESSIVE_COMPONENTS,
  PROGRESSIVE, QUANTIZATION_TABLE, SAMPLE_PRECISION, SAMPLES_PER_LINE, SAMPLING_FACTOR, SAMPLING_FACTORS, WHOLE_FRAME,
};
use crate::Limit;
use crate::codecs::jpeg::{COMPONENT_LENGTH, Components, JpegHeader};
use crate::codecs::reading::MapHeader;
use crate::codecs::{CodecFinding, VideoHeader};
use crate::input::Budget;
use crate::model::{ChromaFormat, ChromaSubsampling, Size};

impl MapHeader for JpegHeader {
  type Output = VideoHeader;

  fn map(&self, _: bool, findings: &mut Vec<CodecFinding>, budget: Option<&mut Budget>) -> Result<VideoHeader, Limit> {
    Ok(image(self, findings, budget.is_some()))
  }
}

/// The coding process of a frame's marker, which sets the values that Table B.2 allows.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Process {
  Baseline,
  Extended,
  Progressive,
  Lossless,
  /// The DHP segment of a hierarchical image, whose frames may take any process but the baseline's limits.
  Hierarchical,
}

/// The normalized fields of an image's frame header, where `kept`, and its warnings in every case.
fn image(header: &JpegHeader, findings: &mut Vec<CodecFinding>, kept: bool) -> VideoHeader {
  let values = &header.values;
  let Some(marker) = values.frame_marker else {
    return VideoHeader::default();
  };
  let process = process(marker);
  let bit_depth = values.sample_precision.and_then(|precision| {
    let allowed = match process {
      Process::Baseline => precision == BASELINE_PRECISION,
      Process::Extended | Process::Progressive => DCT_PRECISIONS.contains(&precision),
      Process::Lossless | Process::Hierarchical => LOSSLESS_PRECISIONS.contains(&precision),
    };
    if !allowed {
      findings.push(SAMPLE_PRECISION);
    }
    allowed.then_some(u64::from(precision))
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
  let chroma_format = chroma(values.component_count, header.components.read(), process, findings)
    .filter(|_| values.interchange_format_version.is_some() || values.field_polarity.is_some());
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

/// The coding process of `marker`, a frame header's or a DHP segment's.
fn process(marker: u8) -> Process {
  if marker == BASELINE {
    Process::Baseline
  } else if EXTENDED.contains(&marker) {
    Process::Extended
  } else if PROGRESSIVE.contains(&marker) {
    Process::Progressive
  } else if LOSSLESS.contains(&marker) {
    Process::Lossless
  } else {
    Process::Hierarchical
  }
}

/// The chroma format of a frame of `count` components whose specifications read whole are `components`, with the
/// warnings of the values that Table B.2 does not allow: none where any is not allowed or not read, where the frame
/// holds neither one component, Y, nor three, Y, Cb and Cr, or where Cb and Cr differ or Y's factors are no multiple
/// of theirs. The specifications are read in place, so that the mapping takes no memory that the budgets do not count
/// (plan section 7.5; the review of revision 206 of plan Phase 4, task 7).
fn chroma(
  count: Option<u8>,
  components: &[[u8; COMPONENT_LENGTH]],
  process: Process,
  findings: &mut Vec<CodecFinding>,
) -> Option<ChromaFormat> {
  let count = count?;
  let mut allowed = true;
  if count == 0 || (process == Process::Progressive && count > MOST_PROGRESSIVE_COMPONENTS) {
    findings.push(COMPONENT_COUNT);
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
    [luma, blue, red] if factors(blue) == factors(red) => subsampling(factors(luma), factors(blue)),
    _ => None,
  }
}

/// The chroma format of Y's sampling factors beside Cb's and Cr's.
fn subsampling((luma_horizontal, luma_vertical): (u8, u8), (horizontal, vertical): (u8, u8)) -> Option<ChromaFormat> {
  let divides = |luma: u8, chroma: u8| luma.checked_rem(chroma) == Some(0);
  if !divides(luma_horizontal, horizontal) || !divides(luma_vertical, vertical) {
    return None;
  }
  let ratio = luma_horizontal
    .checked_div(horizontal)
    .zip(luma_vertical.checked_div(vertical))?;
  let formats = [
    ChromaFormat::Chroma444,
    ChromaFormat::Chroma422,
    ChromaFormat::Chroma420,
    ChromaFormat::Chroma411,
  ];
  CHROMA_RATIOS
    .iter()
    .zip(formats)
    .find(|&(&known, _)| known == ratio)
    .map(|(_, format)| format)
    .or_else(|| {
      Some(ChromaFormat::Other(ChromaSubsampling::of_factors(
        u64::from(ratio.0),
        u64::from(ratio.1),
      )))
    })
}
