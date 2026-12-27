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

//! The characters and counts of a VobSub index text (`ietf-draft-cellar-codec`, section 5.1) that the details' rules
//! and the reader check.

/// The colors of a palette, as the index's `palette` line holds them.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const PALETTE_COLORS: usize = 16;
/// The bytes of one color of the palette, red, green and blue.
pub(crate) const COLOR_BYTES: usize = 3;
/// The digits of one color of the palette, two for each byte.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const COLOR_DIGITS: usize = COLOR_BYTES * 2;
/// The name of the line of the original frame size.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const SIZE: &str = "size";
/// The name of the line of the original palette.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const PALETTE: &str = "palette";
/// The character between the width and the height of the frame size.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const DIMENSIONS_SEPARATOR: char = 'x';
/// The character between two colors of the palette.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const COLOR_SEPARATOR: char = ',';
/// The character that begins a comment line.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const COMMENT: char = '#';
/// The character between a line's name and its value.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const NAME_END: char = ':';
/// The characters that end a line.
#[cfg(any(feature = "serde", fuzzing, cc_media_probe_repository))]
pub(crate) const LINE_ENDS: [char; 2] = ['\r', '\n'];
/// The message of a setting without a name or a value of its line.
#[cfg(feature = "serde")]
pub(crate) const SETTING_MESSAGE: &str = "a setting of a VobSub index holds the name and the value of one line";
