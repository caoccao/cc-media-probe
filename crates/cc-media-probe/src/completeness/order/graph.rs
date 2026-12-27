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

//! `Graph`, events and which of them came before which others.

/// An event of a graph.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub(super) struct Event(usize);

/// Events, each with those that came at once before and after it, by what was taken.
#[derive(Debug, Default)]
pub(super) struct Graph {
  before: Vec<Vec<Event>>,
  after: Vec<Vec<Event>>,
  /// Every pair that was taken, in the order taken.
  taken: Vec<(Event, Event)>,
}

/// How much a graph had taken at some time.
#[derive(Clone, Copy)]
pub(super) struct Mark(usize);

/// Some of the events of a graph.
pub(super) struct Reached(Vec<bool>);

impl Reached {
  /// Whether the event is among them.
  pub(super) fn has(&self, event: Event) -> bool {
    self.0.get(event.0) == Some(&true)
  }
}

impl Graph {
  /// Adds an event of which nothing is known yet.
  pub(super) fn add(&mut self) -> Event {
    let event = Event(self.after.len());
    self.before.push(Vec::new());
    self.after.push(Vec::new());
    event
  }

  /// Takes that `earlier` came before `later`. One event that both are says nothing of an order.
  pub(super) fn place(&mut self, earlier: Event, later: Event) {
    if earlier != later
      && let Some(after) = self.after.get_mut(earlier.0)
      && let Some(before) = self.before.get_mut(later.0)
    {
      after.push(later);
      before.push(earlier);
      self.taken.push((earlier, later));
    }
  }

  /// The events that came at once before that one, by what was taken.
  pub(super) fn right_before(&self, event: Event) -> &[Event] {
    self.before.get(event.0).map_or(&[], Vec::as_slice)
  }

  /// How much was taken so far, to come back to (`back_to`).
  pub(super) fn mark(&self) -> Mark {
    Mark(self.taken.len())
  }

  /// Gives back all that was taken since the `mark`.
  pub(super) fn back_to(&mut self, mark: Mark) {
    while self.taken.len() > mark.0
      && let Some((earlier, later)) = self.taken.pop()
    {
      let after = self.after.get_mut(earlier.0);
      let before = self.before.get_mut(later.0);
      for steps in after.into_iter().chain(before) {
        steps.pop();
      }
    }
  }

  /// Whether the events can have come so: no chain of them leads back to its start. It takes away each event that
  /// nothing left came before, until none is left or each has one before it.
  pub(super) fn is_possible(&self) -> bool {
    let mut left: Vec<usize> = self.before.iter().map(Vec::len).collect();
    let is_first = |(place, count): (usize, &usize)| (*count == 0).then_some(Event(place));
    let mut ready: Vec<Event> = left.iter().enumerate().filter_map(is_first).collect();
    let mut placed = 0_usize;
    while let Some(event) = ready.pop() {
      placed = placed.saturating_add(1);
      for later in self.after.get(event.0).into_iter().flatten() {
        if let Some(count) = left.get_mut(later.0) {
          *count = count.saturating_sub(1);
          if *count == 0 {
            ready.push(*later);
          }
        }
      }
    }
    placed == self.after.len()
  }

  /// Those of `starts` and all that came after one of them.
  pub(super) fn following(&self, starts: &[Event]) -> Reached {
    reached(&self.after, starts)
  }

  /// Those of `ends` and all that came before one of them.
  pub(super) fn leading_to(&self, ends: &[Event]) -> Reached {
    reached(&self.before, ends)
  }
}

/// The events that the `steps` lead to from `starts`, those among them.
fn reached(steps: &[Vec<Event>], starts: &[Event]) -> Reached {
  let mut found = vec![false; steps.len()];
  let mut open = starts.to_vec();
  while let Some(event) = open.pop() {
    if let Some(is_found) = found.get_mut(event.0)
      && !*is_found
    {
      *is_found = true;
      open.extend(steps.get(event.0).into_iter().flatten());
    }
  }
  Reached(found)
}

#[cfg(test)]
mod tests {
  use super::{Event, Graph, Reached};

  /// The graph of that many events with those pairs, the earlier first.
  fn graph(count: usize, pairs: &[(usize, usize)]) -> Graph {
    let mut graph = Graph::default();
    let events: Vec<Event> = (0..count).map(|_| graph.add()).collect();
    for (earlier, later) in pairs {
      graph.place(events[*earlier], events[*later]);
    }
    graph
  }

  #[test]
  fn a_chain_that_leads_back_to_its_start_is_no_order() {
    assert!(graph(0, &[]).is_possible());
    assert!(graph(3, &[(0, 1), (1, 2), (0, 2)]).is_possible());
    assert!(graph(3, &[(2, 1), (1, 0), (2, 1)]).is_possible());
    assert!(!graph(3, &[(0, 1), (1, 2), (2, 0)]).is_possible());
    assert!(!graph(4, &[(0, 1), (1, 2), (2, 1), (2, 3)]).is_possible());
    // An event says nothing of itself.
    assert!(graph(1, &[(0, 0)]).is_possible());
  }

  #[test]
  fn what_was_taken_can_be_given_back() {
    let mut graph = graph(3, &[(0, 1), (1, 2)]);
    let mark = graph.mark();
    graph.place(Event(2), Event(0));
    graph.place(Event(2), Event(1));
    assert!(!graph.is_possible());
    assert!(graph.following(&[Event(2)]).has(Event(1)));
    graph.back_to(mark);
    assert!(graph.is_possible());
    assert!(!graph.following(&[Event(2)]).has(Event(1)));
    assert!(graph.following(&[Event(0)]).has(Event(2)) && graph.leading_to(&[Event(2)]).has(Event(0)));
    graph.back_to(mark);
    assert!(graph.following(&[Event(0)]).has(Event(2)));
  }

  #[test]
  fn an_event_follows_what_a_chain_leads_from() {
    let graph = graph(5, &[(0, 1), (1, 2), (3, 2), (2, 1)]);
    let places = |reached: &Reached| {
      (0..5)
        .filter(|place| reached.has(Event(*place)))
        .collect::<Vec<usize>>()
    };
    for (starts, after, before) in [
      (&[][..], &[][..], &[][..]),
      (&[0], &[0, 1, 2], &[0]),
      (&[1], &[1, 2], &[0, 1, 2, 3]),
      (&[4, 3], &[1, 2, 3, 4], &[3, 4]),
    ] {
      let starts: Vec<Event> = starts.iter().map(|place| Event(*place)).collect();
      assert_eq!(places(&graph.following(&starts)), after, "{starts:?}");
      assert_eq!(places(&graph.leading_to(&starts)), before, "{starts:?}");
    }
  }
}
