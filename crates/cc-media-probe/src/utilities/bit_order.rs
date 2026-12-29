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

//! Order of bits in a byte for binary fields and checksums (RFC 8794 section 11.3.1).

/// The order of a field's bits within the bytes.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum BitOrder {
  /// A field's first bit is its most significant one, and each byte gives its most significant bit first.
  MostSignificantFirst,
  /// A field's first bit is its least significant one, and each byte gives its least significant bit first.
  LeastSignificantFirst,
}
