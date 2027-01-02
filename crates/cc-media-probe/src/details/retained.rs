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

//! What a codec's details tell the reader of a stream without their layout (`json-output.md` section 8): whether they
//! hold anything of a header.

/// The details of a codec header, whatever its codec.
pub(crate) trait RetainedHeader {
  /// Whether the details hold no field that this version knows: each optional member of the kind is absent and each of
  /// its lists is empty. A later version may have read a header of another form, whose fields this version ignores.
  fn is_unread(&self) -> bool;

  /// The shape of the fields, as the parser of this version gives them.
  #[cfg(cc_media_probe_repository)]
  fn retained_shape(&self) -> super::Shape;
}
