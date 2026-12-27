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

//! The value of a stream's line (`docs/design/cli.md` section 8.3): its kind by its stable name, a colon, its codec
//! as `CodecInformation` displays it, then, each only where present and separated by `, `, the video or audio
//! values, the language, the dispositions that are true, `protected`, the stream that it is embedded in, and the
//! title in double quotes. The header status has no part of its own: a state that is not final is a shortfall,
//! which the completeness names with its stream.

use cc_media_probe::Stream;
use cc_media_probe::model::{AudioInformation, Disposition, FrameRateMode, VideoInformation};

use crate::constants::layout::{
  CHANNEL, CHANNELS, COMMENTARY, DEFAULT, DISABLED, DISPLAY, EMBEDDED_IN_STREAM, FORCED, FRAMES_PER_SECOND,
  HEARING_IMPAIRED, HERTZ, LIST_SEPARATOR, ORIGINAL_LANGUAGE, PROTECTED, QUOTATION_MARK, TEXT_DESCRIPTIONS,
  VARIABLE_FRAME_RATE, VISUALLY_IMPAIRED,
};

/// The value of the line of `stream`.
pub(super) fn stream_line(stream: &Stream) -> String {
  let mut parts = Vec::new();
  if let Some(video) = stream.video() {
    video_parts(video, &mut parts);
  }
  if let Some(audio) = stream.audio() {
    audio_parts(audio, &mut parts);
  }
  if let Some(tag) = stream.language().and_then(|language| language.tag()) {
    parts.push(tag.to_owned());
  }
  disposition_parts(stream.disposition(), &mut parts);
  if stream
    .protection()
    .is_some_and(|protection| !protection.declarations().is_empty())
  {
    parts.push(PROTECTED.to_owned());
  }
  if let Some(index) = stream.embedded_in() {
    parts.push(format!("{EMBEDDED_IN_STREAM} {index}"));
  }
  if let Some(title) = stream.title() {
    parts.push(format!("{QUOTATION_MARK}{title}{QUOTATION_MARK}"));
  }
  let mut line = format!("{}: {}", stream.kind().as_str(), stream.codec());
  for part in parts {
    line.push_str(LIST_SEPARATOR);
    line.push_str(&part);
  }
  line
}

/// The visible size; the display size, after `display`, where it differs from the visible size or the visible size
/// is absent; and the frame rate, or `variable frame rate` for an absent rate whose mode is variable.
fn video_parts(video: &VideoInformation, parts: &mut Vec<String>) {
  let visible = video.visible_size();
  if let Some(size) = visible {
    parts.push(size.to_string());
  }
  if let Some(size) = video.display_size().filter(|size| Some(*size) != visible) {
    parts.push(format!("{DISPLAY} {size}"));
  }
  match video.frame_rate() {
    Some(rate) => parts.push(format!("{rate} {FRAMES_PER_SECOND}")),
    None if matches!(video.frame_rate_mode(), FrameRateMode::Variable) => {
      parts.push(VARIABLE_FRAME_RATE.to_owned());
    }
    None => {}
  }
}

/// The sample rate and the channel count.
fn audio_parts(audio: &AudioInformation, parts: &mut Vec<String>) {
  if let Some(rate) = audio.sample_rate() {
    parts.push(format!("{rate} {HERTZ}"));
  }
  if let Some(count) = audio.channel_count() {
    let unit = if count == 1 { CHANNEL } else { CHANNELS };
    parts.push(format!("{count} {unit}"));
  }
}

/// The dispositions that are true, in the order of `api.md` section 6.3; `disabled` for a stream that is not
/// enabled.
fn disposition_parts(disposition: &Disposition, parts: &mut Vec<String>) {
  let flags = [
    (disposition.is_default(), DEFAULT),
    (disposition.is_enabled().map(|enabled| !enabled), DISABLED),
    (disposition.is_forced(), FORCED),
    (disposition.is_hearing_impaired(), HEARING_IMPAIRED),
    (disposition.is_visually_impaired(), VISUALLY_IMPAIRED),
    (disposition.has_text_descriptions(), TEXT_DESCRIPTIONS),
    (disposition.is_original_language(), ORIGINAL_LANGUAGE),
    (disposition.is_commentary(), COMMENTARY),
  ];
  parts.extend(
    flags
      .into_iter()
      .filter(|(flag, _)| *flag == Some(true))
      .map(|(_, name)| name.to_owned()),
  );
}
