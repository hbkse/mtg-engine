//! This turn's events ([`ThisTurn`]): every look at them is noted
//! ([`crate::lookups`]), as they can be reached in no other way than these:
//!
//! - [`any`](ThisTurn::any), [`count`](ThisTurn::count),
//!   [`any_before`](ThisTurn::any_before),
//!   [`total_before`](ThisTurn::total_before) and
//!   [`find_last`](ThisTurn::find_last) note the kind they look for, and its
//!   order only where the answer depends on it;
//! - [`of`](ThisTurn::of) and [`any_of`](ThisTurn::any_of) give the events of
//!   some kinds in order, and note both;
//! - [`since`](ThisTurn::since) gives the last events, and notes nothing
//!   when they're all newer than the point given to [`Lookups::watch`];
//! - as a slice (`Deref`), which can be read in any way, it notes that
//!   everything was looked up. That's always right, only coarse.
//!
//! [`len`](ThisTurn::len) notes nothing: it's a place to look
//! [`since`](ThisTurn::since) later, not an answer. Copying, comparing and
//! saving the record note nothing either.

use crate::event::{EventKind, GameEvent};
use crate::lookups::{self, Kinds};
use crate::shared::Shared;
use serde::{Deserialize, Serialize};

/// The events of this turn, oldest first. Shared by copies of the state
/// until one of them adds an event: most copies only try an action.
#[derive(Clone, Debug, Default, Serialize, Deserialize, schemars::JsonSchema)]
#[serde(transparent)]
pub struct ThisTurn {
    events: Shared<Vec<GameEvent>>,
    /// The watch ([`Lookups::watch`](lookups::Lookups::watch)) this turn
    /// began in, if it began in one: until the next, all its events are new.
    #[serde(skip)]
    began_in: Option<u64>,
}

impl PartialEq for ThisTurn {
    fn eq(&self, other: &Self) -> bool {
        self.events == other.events
    }
}
impl Eq for ThisTurn {}

impl ThisTurn {
    pub fn push(&mut self, event: GameEvent) {
        self.events.push(event);
    }

    /// How many events there are: where the ones after now begin
    /// ([`Self::since`]). The number says nothing else.
    pub fn len(&self) -> usize {
        self.events.len()
    }
    /// Notes that everything was looked up.
    pub fn is_empty(&self) -> bool {
        self[..].is_empty()
    }

    /// Where the events begin that needn't be noted.
    fn new_from(&self) -> usize {
        lookups::new_from(self.began_in)
    }

    /// The events from the `from`th on (none when there are fewer).
    pub fn since(&self, from: usize) -> &[GameEvent] {
        if from < self.new_from() {
            lookups::note_events(Kinds::ALL, true);
        }
        self.events.get(from..).unwrap_or_default()
    }

    /// Whether `pred` holds of an event of this kind.
    pub fn any(&self, kind: EventKind, pred: impl Fn(&GameEvent) -> bool) -> bool {
        self.any_before(usize::MAX, kind, |_, e| pred(e))
    }

    /// Whether `pred` holds of one of the first `end` events, of this kind,
    /// each given with its place (only to give here again).
    pub fn any_before(
        &self,
        end: usize,
        kind: EventKind,
        pred: impl Fn(usize, &GameEvent) -> bool,
    ) -> bool {
        // One of the events the caller takes into account whole is enough.
        let new = self.new_from();
        let newest = self.events.iter().enumerate().take(end).skip(new);
        newest
            .filter(|(_, e)| e.kind() == kind)
            .any(|(i, e)| pred(i, e))
            || self.before(end.min(new), kind).any(|(i, e)| pred(i, e))
    }

    /// How many events of this kind `pred` holds of.
    pub fn count(&self, kind: EventKind, pred: impl Fn(&GameEvent) -> bool) -> usize {
        self.total_before(usize::MAX, kind, |_, e| usize::from(pred(e)))
    }

    /// The sum of `of` over the first `end` events, those of this kind, each
    /// given with its place (only to give here again).
    pub fn total_before<N: std::iter::Sum>(
        &self,
        end: usize,
        kind: EventKind,
        of: impl Fn(usize, &GameEvent) -> N,
    ) -> N {
        self.before(end, kind).map(|(i, e)| of(i, e)).sum()
    }

    /// The order is read only when some of the events the caller doesn't
    /// take into account whole are left out.
    fn before(&self, end: usize, kind: EventKind) -> impl Iterator<Item = (usize, &GameEvent)> {
        lookups::note_events(Kinds::of(kind), end < self.new_from());
        let first = &self.events[..end.min(self.events.len())];
        first
            .iter()
            .enumerate()
            .filter(move |(_, e)| e.kind() == kind)
    }

    /// The events of this kind, each with its place (only to give here
    /// again): for a caller whose result doesn't depend on their order.
    pub fn each(&self, kind: EventKind) -> impl Iterator<Item = (usize, &GameEvent)> {
        self.before(usize::MAX, kind)
    }

    /// The events of this kind, in order, each with its place.
    pub fn of(&self, kind: EventKind) -> impl DoubleEndedIterator<Item = (usize, &GameEvent)> {
        self.any_of(Kinds::of(kind))
    }

    /// The events of these kinds, in order, each with its place.
    pub fn any_of(&self, kinds: Kinds) -> impl DoubleEndedIterator<Item = (usize, &GameEvent)> {
        lookups::note_events(kinds, true);
        self.events
            .iter()
            .enumerate()
            .filter(move |(_, e)| kinds.has(e.kind()))
    }

    /// What `f` makes of the last event of this kind it makes something
    /// of. The order is noted only when there's another it would have made
    /// something else of.
    pub fn find_last<'a, T: PartialEq>(
        &'a self,
        kind: EventKind,
        f: impl Fn(&'a GameEvent) -> Option<T>,
    ) -> Option<T> {
        // One the caller takes into account whole comes after all the
        // others.
        let newest = self.events.iter().skip(self.new_from()).rev();
        if let Some(last) = newest.filter(|e| e.kind() == kind).find_map(&f) {
            return Some(last);
        }
        lookups::note_events(Kinds::of(kind), false);
        let of_kind = self.events.iter().rev().filter(|e| e.kind() == kind);
        let mut found = of_kind.filter_map(f);
        let last = found.next()?;
        if found.any(|other| other != last) {
            lookups::note_events(Kinds::of(kind), true);
        }
        Some(last)
    }

    /// The events, to change what they say (hiding what a player can't
    /// see).
    pub(crate) fn events_mut(&mut self) -> &mut [GameEvent] {
        &mut self.events
    }

    /// The turn is over: its events go to the record of past turns, whose
    /// readers note nothing (the caller keeps that record whole).
    pub(crate) fn end(&mut self) -> Vec<GameEvent> {
        let next = ThisTurn {
            events: Default::default(),
            began_in: Some(lookups::this_watch()),
        };
        Shared::into_inner(std::mem::replace(self, next).events)
    }

    /// The kinds of the events after the ones both records begin with.
    /// (Comparing notes nothing.)
    pub(crate) fn kinds_apart(&self, other: &ThisTurn) -> Kinds {
        if Shared::ptr_eq(&self.events, &other.events) {
            return Kinds::NONE;
        }
        let both = self.events.iter().zip(other.events.iter());
        let alike = both.take_while(|(a, b)| a == b).count();
        let apart = self.events[alike..].iter().chain(&other.events[alike..]);
        apart.fold(Kinds::NONE, |kinds, e| kinds.with(Kinds::of(e.kind())))
    }

    /// The events, nothing noted: for a caller that takes what it reads
    /// into account itself, or whose result doesn't depend on it.
    pub fn unnoted(&self) -> &[GameEvent] {
        &self.events
    }
}

/// Every event, to read in any way.
impl std::ops::Deref for ThisTurn {
    type Target = [GameEvent];
    fn deref(&self) -> &[GameEvent] {
        lookups::note_events(Kinds::ALL, true);
        &self.events
    }
}

impl<'a> IntoIterator for &'a ThisTurn {
    type Item = &'a GameEvent;
    type IntoIter = std::slice::Iter<'a, GameEvent>;
    fn into_iter(self) -> Self::IntoIter {
        self[..].iter()
    }
}

impl From<Vec<GameEvent>> for ThisTurn {
    fn from(events: Vec<GameEvent>) -> ThisTurn {
        ThisTurn {
            events: events.into(),
            began_in: None,
        }
    }
}
