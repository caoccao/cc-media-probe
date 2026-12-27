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

//! The ISO base media family: the file-type box and its brands (`iso-iec-14496-12.md`, the `ftyp` row and the box
//! header's `size`, 0 to the end of the file and 1 for a 64-bit `largesize`), the segment-type box that has its form
//! (3GPP TS 26.244, section 13.2), the brands of MP4 and 3GPP that the MP4 registration authority lists, 3GPP2
//! (C.S0050-B, section 8.1.1), F4V (Adobe F4V/FLV 10.1, section 2.1) and QuickTime (QuickTime File Format, the file
//! type compatibility atom), and a file without a file-type box whose first deciding box is a movie or media data box,
//! which both MP4 and QuickTime may be (`iso-iec-14496-12-2015`, section 4.3.1), or QuickTime's preview atom.
//!
//! The rules walk the top-level boxes from the first, past the leading boxes that may come before the one that decides
//! (W3C ISO BMFF Byte Stream Format, sections 3 and 4), bounded by the limits alone, as the maintainer chose at the
//! review of the proposal. A box's size counts as soon as its bytes are read, and a size that the bytes read fix in
//! part bounds where the next box can start, as the second review of the proposal asked. A brand box decides by its
//! brands in their precedence, the major brand first, each read as it comes, within the end that its size declares or,
//! for a box that extends to the end of the file, the input's end where detection knows it.
//!
//! The walk resumes where its last pass stopped, past the boxes that it passed, as the maintainer chose at the third
//! review of the proposal, which read 1,000 leading boxes in memory walked again from the first at each pass; and a
//! box whose next box's header would end past the largest offset ends the walk, as that review asked, which read a
//! `free` box whose `largesize` is `u64::MAX` ask for that many bytes. The scan of a brand box's brands resumes too,
//! past the brands that name no format, as the review of the task's first part asked, which read an `ftyp` box of
//! unknown brands scanned from its major brand at each pass, since the brands run to the box's end, which bounds
//! their number alone (`iso-iec-14496-12-2015`, section 4.3.2). A read that gives nothing at a position says only
//! that the input ends there or before (`api.md` section 4.4; plan section 7.5): the sixth review read the validation
//! check take a whole input from a positional source that states no length as cut where its chain ended at the end,
//! and this walk did the same with a whole file of leading boxes, which bytes in memory give as unknown; as the
//! maintainer chose there, the walk asks for the byte before such a position, which shows whether the input ends there.

use crate::detect::bits::least_big_endian;
use crate::detect::constants::containers::{
  BOX_HEADER_LENGTH, BOX_SIZE_LENGTH, BOX_TYPE_LENGTH, BRAND_LENGTH, COMPATIBLE_BRANDS_AT, F4V_BRAND, FILE_TYPE,
  LARGE_BOX_HEADER_LENGTH, LARGE_BOX_SIZE, LARGE_SIZE_LENGTH, LEADING_BOXES, MOVIE_BOXES, MOVIE_FRAGMENT, MP4_BRANDS,
  PREVIEW_ATOM, QUICKTIME_BRAND, SEGMENT_TYPE, SMALLEST_BOX_SIZE, THREE_GPP_BRANDS, THREE_GPP2_BRANDS, TO_END_BOX_SIZE,
};
use crate::detect::entry::Family;
use crate::detect::evaluation::Evaluation;
use crate::detect::held::Cut;
use crate::detect::level::Level;
use crate::detect::progress::Walker;
use crate::detect::view::View;

/// What a rule of the family looks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Target {
  /// MP4.
  Mp4,
  /// 3GPP.
  ThreeGpp,
  /// 3GPP2.
  ThreeGpp2,
  /// F4V.
  F4v,
  /// QuickTime.
  QuickTime,
  /// The family itself.
  Family,
}

/// What a top-level box's type is to detection.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Kind {
  /// A file-type or segment-type box, which decides by its brands.
  Brands,
  /// A movie fragment, which begins a media segment of the family.
  Fragment,
  /// A movie or media data box of a file without a file-type box, MP4 or QuickTime.
  Movie,
  /// QuickTime's preview atom.
  Preview,
  /// A box that may come before the one that decides.
  Leading,
}

/// A box's size as far as the bytes read hold it.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Extent {
  /// Its size is not read yet.
  Unknown,
  /// It extends to the end of the file.
  ToEnd,
  /// It is at least `least` bytes long, and exactly that long where `exact`.
  Bytes { least: usize, exact: bool },
}

/// What the walk of the top-level boxes found.
enum Walk {
  /// A deciding box, whose body starts at `body` and ends at `end`, unknown for a box that extends to the end.
  Found {
    kind: Kind,
    body: usize,
    end: Option<usize>,
  },
  /// The bytes read end in the header of the box at `at`, of `header` bytes, which can be of one of `kinds`.
  Cut {
    at: usize,
    kinds: Vec<Kind>,
    header: usize,
    extent: Extent,
  },
  /// The bytes rule the family out: a type that no rule knows, or a size that is no box's.
  Contradicted,
  /// Only leading boxes come before the input's end, or before a leading box that extends to it.
  Ended,
}

/// The kind of a box of type `name`.
fn kind_of(name: &[u8]) -> Option<Kind> {
  if name == FILE_TYPE || name == SEGMENT_TYPE {
    Some(Kind::Brands)
  } else if name == MOVIE_FRAGMENT {
    Some(Kind::Fragment)
  } else if MOVIE_BOXES.contains(&name) {
    Some(Kind::Movie)
  } else if name == PREVIEW_ATOM {
    Some(Kind::Preview)
  } else if LEADING_BOXES.contains(&name) {
    Some(Kind::Leading)
  } else {
    None
  }
}

/// Whether a box of `kind` with a header of `header` bytes can have `extent`: a brand box holds its major brand, its
/// minor version and whole compatible brands, and a leading box that extends to the end leaves nothing to decide.
fn fits(kind: Kind, header: usize, extent: Extent) -> bool {
  match (kind, extent) {
    (Kind::Leading, Extent::ToEnd) => false,
    (Kind::Brands, Extent::Bytes { least, exact }) => {
      let brands = least.checked_sub(header.saturating_add(COMPATIBLE_BRANDS_AT));
      !exact || brands.is_some_and(|brands| brands.is_multiple_of(BRAND_LENGTH))
    }
    _ => true,
  }
}

/// The kinds of the box types that `name` begins which a box of `extent` can be.
fn kinds_beginning(name: &[u8], header: usize, extent: Extent) -> Vec<Kind> {
  [FILE_TYPE, SEGMENT_TYPE, MOVIE_FRAGMENT, PREVIEW_ATOM]
    .into_iter()
    .chain(MOVIE_BOXES)
    .chain(LEADING_BOXES)
    .filter(|known| known.starts_with(name))
    .filter_map(kind_of)
    .filter(|kind| fits(*kind, header, extent))
    .collect()
}

/// A big-endian number of at most eight bytes.
fn number(bytes: &[u8]) -> u64 {
  least_big_endian(bytes, bytes.len())
}

/// The header length and the extent of the box at `at`, as far as the bytes read hold its size and `largesize`; none
/// where they rule every box out.
fn extent_of(view: &View, at: usize, size: &[u8]) -> Option<(usize, Extent)> {
  if size.len() < BOX_SIZE_LENGTH {
    return Some((BOX_HEADER_LENGTH, Extent::Unknown));
  }
  let bytes = |value: u64| usize::try_from(value).unwrap_or(usize::MAX);
  match number(size) {
    TO_END_BOX_SIZE => Some((BOX_HEADER_LENGTH, Extent::ToEnd)),
    LARGE_BOX_SIZE => {
      let large = view.available(at.saturating_add(BOX_HEADER_LENGTH), LARGE_SIZE_LENGTH);
      let least = bytes(least_big_endian(large, LARGE_SIZE_LENGTH));
      let exact = large.len() == LARGE_SIZE_LENGTH;
      if exact && least < LARGE_BOX_HEADER_LENGTH {
        return None;
      }
      let least = least.max(LARGE_BOX_HEADER_LENGTH);
      Some((LARGE_BOX_HEADER_LENGTH, Extent::Bytes { least, exact }))
    }
    size if size < SMALLEST_BOX_SIZE => None,
    size => Some((
      BOX_HEADER_LENGTH,
      Extent::Bytes {
        least: bytes(size),
        exact: true,
      },
    )),
  }
}

/// Walks the top-level boxes from the view's start to the first that decides, from the first box that an earlier pass
/// did not pass.
fn walk(view: &View) -> Walk {
  let start = view.absolute(0);
  let mut at = view.progress().resume(Walker::Boxes, start);
  loop {
    view.progress().visit();
    if at > 0 && view.length() == Some(at) {
      return Walk::Ended;
    }
    // Where a read that gave nothing at the next box only bounds the input's end, the byte before shows whether the
    // walk ends there, which the rules ask for.
    if at > 0 && view.length().is_none() && view.cut_at(at) == Cut::InputEnd {
      view.available(at.saturating_sub(1), 1);
    }
    let header = view.available(at, BOX_HEADER_LENGTH);
    let name = header.get(BOX_SIZE_LENGTH..).unwrap_or_default();
    let Some((length, extent)) = extent_of(view, at, header.get(..BOX_SIZE_LENGTH).unwrap_or(header)) else {
      return Walk::Contradicted;
    };
    let kinds = kinds_beginning(name, length, extent);
    if kinds.is_empty() {
      return Walk::Contradicted;
    }
    let cut = name.len() < BOX_TYPE_LENGTH || matches!(extent, Extent::Bytes { exact: false, .. });
    if cut {
      return Walk::Cut {
        at,
        kinds,
        header: length,
        extent,
      };
    }
    let Some(kind) = kind_of(name) else {
      return Walk::Contradicted;
    };
    let end = match extent {
      Extent::Bytes { least, .. } => match at.checked_add(least) {
        Some(end) => Some(end),
        None => return Walk::Contradicted,
      },
      Extent::ToEnd | Extent::Unknown => None,
    };
    if kind != Kind::Leading {
      return Walk::Found {
        kind,
        body: at.saturating_add(length),
        end,
      };
    }
    // The next box starts where this one ends, whether or not the input holds its bytes: the input's end inside it
    // leaves the deciding box to come, and the walk waits for it.
    match end {
      Some(next) if next.checked_add(BOX_HEADER_LENGTH).is_some() => {
        at = next;
        view.progress().keep(Walker::Boxes, start, next);
      }
      Some(_) | None => return Walk::Ended,
    }
  }
}

/// The format that a brand names, if any.
fn brand_target(brand: &[u8]) -> Option<Target> {
  if brand == QUICKTIME_BRAND {
    Some(Target::QuickTime)
  } else if brand == F4V_BRAND {
    Some(Target::F4v)
  } else if MP4_BRANDS.contains(&brand) {
    Some(Target::Mp4)
  } else if THREE_GPP_BRANDS.contains(&brand) {
    Some(Target::ThreeGpp)
  } else if THREE_GPP2_BRANDS.contains(&brand) {
    Some(Target::ThreeGpp2)
  } else {
    None
  }
}

/// Whether a brand that `read` begins can name `target`.
fn can_name(read: &[u8], target: Target) -> bool {
  let brands: &[&[u8]] = match target {
    Target::Mp4 => &MP4_BRANDS,
    Target::ThreeGpp => &THREE_GPP_BRANDS,
    Target::ThreeGpp2 => &THREE_GPP2_BRANDS,
    Target::F4v => &[F4V_BRAND],
    Target::QuickTime => &[QUICKTIME_BRAND],
    Target::Family => &[],
  };
  brands.iter().any(|brand| brand.starts_with(read))
}

/// The least length of an input whose box at `at`, of one of `kinds`, with a header of `header` bytes and
/// `extent`, can still decide for `target`: a brand box with its major brand, and its minor version too where it
/// extends to the end of the file, since only that holds the box's structure (`brands`), or every brand for the
/// family, a deciding box's header, or a leading box to its least end and then the least that decides after it. The
/// second review of the task's first part read seven bytes of such a box ask for 12, where MP4 decides at 16. A brand
/// box whose fields would end past the largest offset decides nothing, as `brands` judges it.
fn least_box(target: Target, at: usize, kinds: &[Kind], header: usize, extent: Extent) -> Option<usize> {
  let after_header = at.checked_add(header)?;
  let box_end = match extent {
    Extent::Bytes { least, .. } => at.checked_add(least)?.max(after_header),
    Extent::Unknown | Extent::ToEnd => after_header,
  };
  let deciding_after = match target {
    Target::Family | Target::Mp4 | Target::QuickTime => BOX_HEADER_LENGTH,
    Target::ThreeGpp | Target::ThreeGpp2 | Target::F4v => BOX_HEADER_LENGTH.saturating_add(BRAND_LENGTH),
  };
  let fresh = |kind: &Kind| match (kind, target) {
    (Kind::Brands, Target::Family) => after_header
      .checked_add(COMPATIBLE_BRANDS_AT)
      .map(|compatible| box_end.max(compatible)),
    (Kind::Brands, _) if extent == Extent::ToEnd => after_header.checked_add(COMPATIBLE_BRANDS_AT),
    (Kind::Brands, _) => after_header.checked_add(BRAND_LENGTH),
    (Kind::Fragment, Target::Family)
    | (Kind::Movie, Target::Mp4 | Target::QuickTime)
    | (Kind::Preview, Target::QuickTime) => Some(after_header),
    (Kind::Leading, _) => box_end.checked_add(deciding_after),
    _ => None,
  };
  kinds.iter().filter_map(fresh).min()
}

/// The evaluation of the brands of the brand box whose body is `body`, up to `declared`, for `target`. A box that
/// extends to the end of the file ends at the input's end, where detection knows it, and is held to the same structure
/// there; where detection does not, it holds its minor version once the bytes read pass it (the second review of the
/// proposal, which read a box of `mp42` alone at the input's end identified). A box whose minor version would end past
/// the largest offset has no room for it, whatever the input's end: the third review of the task's first part read a
/// box of `mp41` alone in the last 12 bytes of an input of `u64::MAX` bytes identified, where that end saturated.
fn brands(view: &View, body: usize, declared: Option<usize>, target: Target) -> Evaluation {
  let Some(compatible) = body.checked_add(COMPATIBLE_BRANDS_AT) else {
    return Evaluation::NoMatch;
  };
  let end = declared.or_else(|| view.length());
  if let Some(end) = end
    && (end < compatible || !(end.saturating_sub(compatible)).is_multiple_of(BRAND_LENGTH))
  {
    return Evaluation::NoMatch;
  }
  let minor_held = end.is_some() || view.available(body, COMPATIBLE_BRANDS_AT).len() == COMPATIBLE_BRANDS_AT;
  let start = view.absolute(body);
  let mut at = body.saturating_add(view.progress().resume(Walker::Brands, start));
  loop {
    view.progress().visit();
    let after = at.saturating_add(BRAND_LENGTH);
    if end.is_some_and(|end| after > end) {
      return if target == Target::Family {
        Evaluation::Family(Family::IsoBaseMedia)
      } else {
        Evaluation::NoMatch
      };
    }
    let read = view.available(at, BRAND_LENGTH);
    let next = if at == body { compatible } else { after };
    if read.len() == BRAND_LENGTH {
      match brand_target(read) {
        Some(named) if named != target => return Evaluation::NoMatch,
        Some(_) if !minor_held => return Evaluation::pending(view.absolute(compatible)),
        Some(_) => return Evaluation::Match(Level::Certain),
        None => {
          at = next;
          view.progress().keep(Walker::Brands, start, next.saturating_sub(body));
          continue;
        }
      }
    }
    // The brand is cut: it may name the target, or else name nothing, so that the next brand may.
    let least = match target {
      Target::Family => end.unwrap_or(after).max(after),
      _ if can_name(read, target) && minor_held => after,
      _ if can_name(read, target) => compatible.max(after),
      _ if end.is_some_and(|end| next.saturating_add(BRAND_LENGTH) > end) => return Evaluation::NoMatch,
      _ => next.saturating_add(BRAND_LENGTH),
    };
    return Evaluation::pending(view.absolute(least));
  }
}

/// The evaluation of the family's rule for `target`.
fn evaluate(view: &View, target: Target) -> Evaluation {
  match walk(view) {
    Walk::Found {
      kind: Kind::Brands,
      body,
      end,
    } => brands(view, body, end, target),
    Walk::Found {
      kind: Kind::Fragment, ..
    } if target == Target::Family => Evaluation::Family(Family::IsoBaseMedia),
    Walk::Found { kind: Kind::Movie, .. } if matches!(target, Target::Mp4 | Target::QuickTime) => {
      Evaluation::Match(Level::Medium)
    }
    Walk::Found {
      kind: Kind::Preview, ..
    } if target == Target::QuickTime => Evaluation::Match(Level::Medium),
    Walk::Cut {
      at,
      kinds,
      header,
      extent,
    } => least_box(target, at, &kinds, header, extent)
      .map_or(Evaluation::NoMatch, |least| Evaluation::pending(view.absolute(least))),
    Walk::Found { .. } | Walk::Contradicted | Walk::Ended => Evaluation::NoMatch,
  }
}

/// The family, where the deciding box is a brand box that names no listed brand, or a movie fragment.
pub(crate) fn family(view: &View) -> Evaluation {
  evaluate(view, Target::Family)
}

/// MP4: a brand of MP4, or a movie or media data box without a file-type box.
pub(crate) fn mp4(view: &View) -> Evaluation {
  evaluate(view, Target::Mp4)
}

/// 3GPP: a brand of 3GPP.
pub(crate) fn three_gpp(view: &View) -> Evaluation {
  evaluate(view, Target::ThreeGpp)
}

/// 3GPP2: a brand of 3GPP2.
pub(crate) fn three_gpp2(view: &View) -> Evaluation {
  evaluate(view, Target::ThreeGpp2)
}

/// F4V: the brand of F4V.
pub(crate) fn f4v(view: &View) -> Evaluation {
  evaluate(view, Target::F4v)
}

/// QuickTime: the brand of QuickTime, or a movie, media data or preview atom of a file without a file type atom.
pub(crate) fn quicktime(view: &View) -> Evaluation {
  evaluate(view, Target::QuickTime)
}
