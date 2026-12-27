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

//! `Layout`, the bytes of a toy file as its elements are written: each element's length once its body is written,
//! and each title reference's offset once every element is, from the labels.

use std::collections::HashMap;

use super::constants::{
  CODE_LENGTH, ELEMENT_HEADER_LENGTH, ELEMENT_LENGTH_BITS, LENGTH_FIELD_LENGTH, LIST_CODE, OFFSET_LENGTH,
};
use super::element::{Content, ToyElement};
use crate::builder::BuildError;

/// The error of a body of `length` bytes, which its element's 32-bit length cannot state.
fn too_wide(length: usize) -> BuildError {
  BuildError::TooWide {
    value: u64::try_from(length).unwrap_or(u64::MAX),
    bits: ELEMENT_LENGTH_BITS,
  }
}

/// The number of bytes that `element` and its children take once written, whatever lengths they state: a header and
/// the body, or the stray bytes alone, and for lists that `nested_lists` gives a header each, without a loop.
fn encoded_length(element: &ToyElement) -> usize {
  let body = match &element.content {
    Content::Stray(bytes) => return bytes.len(),
    Content::Body(body) => body.len(),
    Content::Children(children) => children.iter().map(encoded_length).fold(0, usize::saturating_add),
    Content::Nested { depth, innermost } => depth
      .saturating_sub(1)
      .saturating_mul(ELEMENT_HEADER_LENGTH)
      .saturating_add(encoded_length(innermost)),
    Content::Reference(_) => OFFSET_LENGTH,
  };
  ELEMENT_HEADER_LENGTH.saturating_add(body)
}

/// The bytes written so far, the offset of each label, and the place of each reference's offset.
#[derive(Debug, Default)]
pub(crate) struct Layout {
  bytes: Vec<u8>,
  labels: HashMap<String, u64>,
  references: Vec<(usize, String)>,
}

impl Layout {
  /// Appends `bytes` as they are.
  pub(crate) fn raw(&mut self, bytes: &[u8]) {
    self.bytes.extend_from_slice(bytes);
  }

  /// Appends `element` and its children, with its length computed unless it states one. Lists that `nested_lists`
  /// gives are written with a loop, so only lists given one by one recurse.
  pub(crate) fn element(&mut self, element: &ToyElement) -> Result<(), BuildError> {
    if let Content::Stray(bytes) = &element.content {
      self.raw(bytes);
      return Ok(());
    }
    if let Some(label) = &element.marks.label {
      let offset = u64::try_from(self.bytes.len()).unwrap_or(u64::MAX);
      if self.labels.insert(label.clone(), offset).is_some() {
        return Err(BuildError::DuplicateLabel(label.clone()));
      }
    }
    let length_field = self.header(element.code);
    match &element.content {
      Content::Body(body) => self.raw(body),
      Content::Children(children) => {
        for child in children {
          self.element(child)?;
        }
      }
      Content::Nested { depth, innermost } => {
        self.nested(depth.saturating_sub(1), innermost, element.marks.length.is_some())?;
      }
      Content::Reference(label) => {
        self.references.push((self.bytes.len(), label.clone()));
        self.raw(&[0; OFFSET_LENGTH]);
      }
      Content::Stray(_) => {}
    }
    self.close(length_field, element.marks.length)
  }

  /// Appends `count` lists, one inside the other, in the body of the list being written, with `innermost` inside
  /// them, by a loop. The first list whose length is computed, the outermost unless `outermost_stated`, holds the
  /// headers of the lists inside it and the innermost element, so a body that no 32-bit length holds is
  /// `BuildError::TooWide` before any of them is written, and every list inside it holds less. The lists' length
  /// fields follow one another, a header apart.
  fn nested(&mut self, count: usize, innermost: &ToyElement, outermost_stated: bool) -> Result<(), BuildError> {
    let inside_first_computed = if outermost_stated {
      count.checked_sub(1)
    } else {
      Some(count)
    };
    if let Some(lists) = inside_first_computed {
      let body = lists
        .saturating_mul(ELEMENT_HEADER_LENGTH)
        .saturating_add(encoded_length(innermost));
      if u32::try_from(body).is_err() {
        return Err(too_wide(body));
      }
    }
    let first_length_field = self.bytes.len().saturating_add(CODE_LENGTH);
    for _ in 0..count {
      self.header(LIST_CODE);
    }
    self.element(innermost)?;
    for level in (0..count).rev() {
      let length_field = first_length_field.saturating_add(level.saturating_mul(ELEMENT_HEADER_LENGTH));
      self.close(length_field, None)?;
    }
    Ok(())
  }

  /// Appends the header of an element of `code`, with its length to be written, and gives the place of the length.
  fn header(&mut self, code: [u8; CODE_LENGTH]) -> usize {
    self.raw(&code);
    let length_field = self.bytes.len();
    self.raw(&[0; LENGTH_FIELD_LENGTH]);
    length_field
  }

  /// Writes the length of the element whose length field is at `length_field` and whose body the bytes end: the
  /// `stated` length, or the computed one.
  fn close(&mut self, length_field: usize, stated: Option<u32>) -> Result<(), BuildError> {
    let written = self
      .bytes
      .len()
      .saturating_sub(length_field.saturating_add(LENGTH_FIELD_LENGTH));
    let length = match stated {
      Some(length) => length,
      None => u32::try_from(written).map_err(|_| too_wide(written))?,
    };
    self.patch(length_field, &length.to_be_bytes());
    Ok(())
  }

  /// The bytes, with each reference's offset written from its label.
  pub(crate) fn into_bytes(mut self) -> Result<Vec<u8>, BuildError> {
    for (place, label) in std::mem::take(&mut self.references) {
      let offset = self
        .labels
        .get(&label)
        .ok_or_else(|| BuildError::UnknownLabel(label.clone()))?;
      self.patch(place, &offset.to_be_bytes());
    }
    Ok(self.bytes)
  }

  /// Writes `value` over the bytes at `place`.
  fn patch(&mut self, place: usize, value: &[u8]) {
    if let Some(target) = self.bytes.get_mut(place..place.saturating_add(value.len())) {
      target.copy_from_slice(value);
    }
  }
}
