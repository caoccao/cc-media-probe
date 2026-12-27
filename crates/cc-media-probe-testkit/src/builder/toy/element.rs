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

//! `ToyElement`, one element of a toy file as values (`docs/design/toy-format.md` sections 2.2 and 2.3), whose
//! length and, for a title reference, offset `ToyFile::build` computes.

use super::constants::{
  CODE_LENGTH, COMPANION_CODE, COMPRESSED_DECLARATIONS_CODE, COMPRESSED_STREAM_CODE, LIST_CODE, PACKET_CODE,
  STREAM_CODE, TITLE_CODE, TITLE_REFERENCE_CODE, TOY_CODEC,
};
use super::modes::{ToyFraming, ToyRepresentation};
use crate::builder::zlib_stored;

/// What an element holds.
#[derive(Debug, Clone, PartialEq, Eq)]
pub(crate) enum Content {
  /// A body of these bytes.
  Body(Vec<u8>),
  /// A list's elements.
  Children(Vec<ToyElement>),
  /// `depth` lists in all, one inside the other, the outermost being the element itself, the innermost holding
  /// `innermost`, which the build writes with a loop: no tree of that depth is built, kept or dropped.
  Nested {
    /// The number of lists, at least 1.
    depth: usize,
    /// What the innermost list holds.
    innermost: Box<ToyElement>,
  },
  /// A title reference to the element of this label, whose offset the build computes.
  Reference(String),
  /// Bytes that belong to no element, written as they are, without a header.
  Stray(Vec<u8>),
}

/// One element of a toy file: its code and its content, with an optional label that a title reference names, and
/// an optional length that the build writes instead of the computed one.
///
/// ```
/// use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile, ToyFraming, ToyRepresentation};
///
/// // Two declarations, compressed together in stored blocks: the zlib header, one block of their 14 bytes and the
/// // Adler-32. A declaration inside holds a body alone, so a stream whose packets are compressed is a `ZSTR` of its
/// // own, after them.
/// let declarations = ToyElement::compressed_declarations(&[
///   ToyElement::toy_stream(1, ToyFraming::Packet),
///   ToyElement::stream(2, ToyFraming::Stream, ToyRepresentation::TwoByteLengths, *b"TCOD"),
/// ]);
/// let packets = ToyElement::compressed_stream(3, ToyFraming::Packet, ToyRepresentation::OneByteLengths, *b"TCOD");
/// let compressed = ToyFile::new().element(declarations).element(packets).build().unwrap();
/// assert_eq!(&compressed[12..20], b"ZDCL\0\0\0\x19");
/// assert_eq!(&compressed[27..34], &[1, 0, 0, b'T', b'C', b'O', b'D']);
/// assert_eq!(&compressed[34..41], &[2, 1, 1, b'T', b'C', b'O', b'D']);
/// assert_eq!(&compressed[45..60], b"ZSTR\0\0\0\x07\x03\0\0TCOD");
///
/// let file = ToyFile::new()
///   .element(ToyElement::toy_stream(1, ToyFraming::Packet))
///   .element(ToyElement::list(vec![ToyElement::title("Main").labeled("main")]))
///   .element(ToyElement::title_reference("main"))
///   .element(ToyElement::title("cut").with_length(9))
///   .build()
///   .unwrap();
/// // The reference holds the offset of the labeled title, 35: the header's 12, the declaration's 15 and the list's
/// // header of 8 bytes before it.
/// assert_eq!(&file[55..63], &35_u64.to_be_bytes());
/// // The last title states a length of 9 for its 3 bytes.
/// assert_eq!(&file[67..74], b"\0\0\0\x09cut");
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ToyElement {
  pub(crate) code: [u8; CODE_LENGTH],
  pub(crate) content: Content,
  pub(crate) marks: Marks,
}

/// What an element is marked with besides its values: the label that a title reference names, and the length that
/// the build writes instead of the computed one.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub(crate) struct Marks {
  pub(crate) label: Option<String>,
  pub(crate) length: Option<u32>,
}

impl ToyElement {
  /// An element of any code with this body.
  #[must_use]
  pub fn new(code: [u8; CODE_LENGTH], body: &[u8]) -> ToyElement {
    ToyElement::of(code, Content::Body(body.to_vec()))
  }

  /// A stream declaration with every field given.
  #[must_use]
  pub fn stream(
    number: u8,
    framing: ToyFraming,
    representation: ToyRepresentation,
    codec: [u8; CODE_LENGTH],
  ) -> ToyElement {
    let body = [&[number, framing.code(), representation.code()][..], &codec].concat();
    ToyElement::of(STREAM_CODE, Content::Body(body))
  }

  /// A stream declaration whose packets are each a zlib stream, `ZSTR`, with every field given, as `stream` has them.
  #[must_use]
  pub fn compressed_stream(
    number: u8,
    framing: ToyFraming,
    representation: ToyRepresentation,
    codec: [u8; CODE_LENGTH],
  ) -> ToyElement {
    let declaration = ToyElement::stream(number, framing, representation, codec);
    ToyElement::of(COMPRESSED_STREAM_CODE, declaration.content)
  }

  /// Stream declarations compressed together, `ZDCL`: the bodies of `declarations`, made with `stream` or
  /// `toy_stream`, one after another, in a zlib stream of stored blocks (`zlib_stored`). An element without a body
  /// of its own adds nothing, and one made with `compressed_stream` gives its body alone, a plain declaration, since
  /// a declaration inside holds no code: a stream whose packets are compressed is a `ZSTR` of its own, as the second
  /// review of plan Phase 3, task 14, found of this example.
  #[must_use]
  pub fn compressed_declarations(declarations: &[ToyElement]) -> ToyElement {
    let inflated: Vec<u8> = declarations
      .iter()
      .filter_map(|declaration| match &declaration.content {
        Content::Body(body) => Some(body.as_slice()),
        _ => None,
      })
      .flatten()
      .copied()
      .collect();
    ToyElement::new(COMPRESSED_DECLARATIONS_CODE, &zlib_stored(&inflated))
  }

  /// A stream of the toy codec, whose units have one-byte lengths.
  #[must_use]
  pub fn toy_stream(number: u8, framing: ToyFraming) -> ToyElement {
    ToyElement::stream(number, framing, ToyRepresentation::OneByteLengths, TOY_CODEC)
  }

  /// A packet of stream `number`.
  #[must_use]
  pub fn packet(number: u8, payload: &[u8]) -> ToyElement {
    ToyElement::of(PACKET_CODE, Content::Body([&[number][..], payload].concat()))
  }

  /// A title.
  #[must_use]
  pub fn title(text: &str) -> ToyElement {
    ToyElement::new(TITLE_CODE, text.as_bytes())
  }

  /// A reference to the element labeled `label`, whose offset the build computes; a label that no element has
  /// fails the build.
  #[must_use]
  pub fn title_reference(label: &str) -> ToyElement {
    ToyElement::of(TITLE_REFERENCE_CODE, Content::Reference(label.to_owned()))
  }

  /// A reference that holds `offset` as it is, such as an offset that no title has.
  #[must_use]
  pub fn title_reference_at(offset: u64) -> ToyElement {
    ToyElement::new(TITLE_REFERENCE_CODE, &offset.to_be_bytes())
  }

  /// A list of `children`.
  #[must_use]
  pub fn list(children: Vec<ToyElement>) -> ToyElement {
    ToyElement::of(LIST_CODE, Content::Children(children))
  }

  /// `depth` lists, one inside the other, the innermost holding `innermost`, or `innermost` itself for a depth of
  /// 0. The build writes them with a loop, so a list nested deeper than any test's stack allows builds, such as a
  /// file beyond a raised nesting limit; a label or a length marks the outermost list. A depth whose list headers
  /// and `innermost` together no 32-bit length holds is `BuildError::TooWide` at the build, before any of them is
  /// written.
  ///
  /// ```
  /// use cc_media_probe_testkit::builder::BuildError;
  /// use cc_media_probe_testkit::builder::toy::{ToyElement, ToyFile};
  ///
  /// let nested = |element| ToyFile::new().element(element).build();
  /// let by_hand = ToyElement::list(vec![ToyElement::list(vec![ToyElement::title("Deep")])]);
  /// assert_eq!(nested(ToyElement::nested_lists(2, ToyElement::title("Deep"))), nested(by_hand));
  /// let deep = nested(ToyElement::nested_lists(100_000, ToyElement::title("Deep"))).unwrap();
  /// assert_eq!(deep.len(), 12 + 100_000 * 8 + 12);
  /// let too_deep = nested(ToyElement::nested_lists(usize::MAX, ToyElement::title("Deep")));
  /// assert!(matches!(too_deep, Err(BuildError::TooWide { bits: 32, .. })));
  /// ```
  #[must_use]
  pub fn nested_lists(depth: usize, innermost: ToyElement) -> ToyElement {
    if depth == 0 {
      return innermost;
    }
    let innermost = Box::new(innermost);
    ToyElement::of(LIST_CODE, Content::Nested { depth, innermost })
  }

  /// A companion named by `identifier`.
  #[must_use]
  pub fn companion(identifier: &str) -> ToyElement {
    ToyElement::new(COMPANION_CODE, identifier.as_bytes())
  }

  /// Bytes that belong to no element, written as they are without a header, such as a list's rest too short for a
  /// header. A label or a length on them is ignored.
  #[must_use]
  pub fn stray(bytes: &[u8]) -> ToyElement {
    ToyElement::of([0; CODE_LENGTH], Content::Stray(bytes.to_vec()))
  }

  /// The same element with a label, which a title reference names.
  #[must_use]
  pub fn labeled(mut self, label: &str) -> ToyElement {
    self.marks.label = Some(label.to_owned());
    self
  }

  /// The same element with `length` written as its body's length instead of the computed one.
  #[must_use]
  pub fn with_length(mut self, length: u32) -> ToyElement {
    self.marks.length = Some(length);
    self
  }

  /// An element of `code` holding `content`.
  fn of(code: [u8; CODE_LENGTH], content: Content) -> ToyElement {
    let marks = Marks::default();
    ToyElement { code, content, marks }
  }
}
