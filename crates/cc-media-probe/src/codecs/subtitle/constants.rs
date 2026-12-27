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

//! WebVTT, section 4.1, "WebVTT line terminator": the characters that end a line of the header texts.

/// U+000A LINE FEED, which ends a line alone or after a carriage return.
pub(super) const LINE_FEED: u8 = b'\n';
/// U+000D CARRIAGE RETURN, which ends a line alone or before a line feed.
pub(super) const CARRIAGE_RETURN: u8 = b'\r';
/// The bytes of a carriage return and the line feed after it, which end one line together.
pub(super) const TERMINATOR_PAIR: usize = 2;
