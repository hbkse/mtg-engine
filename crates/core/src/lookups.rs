//! What was looked up of the parts of the state that nearly always nothing
//! asks about: this turn's events, and the order of things that are only
//! collections.
//!
//! A search over lines of play meets the same position again and again,
//! reached by the same actions in another order, and the states differ in
//! just these parts. Rather than judge from the cards what could ask about
//! them, the engine notes what did ([`Lookups`]): no result depended on
//! anything it didn't note.
//!
//! The notes are the thread's. They only ever say too much, never too
//! little, and nothing in the engine reads them.

use crate::event::EventKind;
use crate::object::GameObject;
use std::cell::Cell;

/// A set of kinds of event.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Kinds(u128);

impl Kinds {
    pub const NONE: Kinds = Kinds(0);
    pub const ALL: Kinds = Kinds(u128::MAX);

    pub fn of(kind: EventKind) -> Kinds {
        // (`EventKind::TurnBegan` is the last.)
        const { assert!((EventKind::TurnBegan as u32) < u128::BITS) };
        Kinds(1 << (kind as u32))
    }
    pub fn has(self, kind: EventKind) -> bool {
        self.0 & Kinds::of(kind).0 != 0
    }
    pub fn with(self, other: Kinds) -> Kinds {
        Kinds(self.0 | other.0)
    }
    /// Whether every kind of `other` is in it.
    pub fn covers(self, other: Kinds) -> bool {
        other.0 & !self.0 == 0
    }
}

/// What was looked up on this thread since it was last taken.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Lookups {
    /// The kinds of event of this turn something asked about.
    pub kinds: Kinds,
    /// The kinds whose order, among themselves and each other, an answer
    /// depended on (all of them in `kinds` too).
    pub ordered: Kinds,
    /// The order of a graveyard (rule 404.2).
    pub graveyard_order: bool,
    /// Something was picked at random from a list: what comes out depends
    /// on the order of the list, whatever it's made from.
    pub picked: bool,
    /// The timestamp of an object that isn't one of those with
    /// [`timed_effects`], as that of an ability it was given (rule 613.7a).
    pub given_statics: bool,
    /// Everything that left this turn was gone through, not only what
    /// something named.
    pub departed: bool,
    /// How many times abilities resolved this turn.
    pub resolutions: bool,
    /// Which spell a permanent was (rule 400.7d).
    pub spells_they_were: bool,
}

impl Lookups {
    pub const NONE: Lookups = Lookups {
        kinds: Kinds::NONE,
        ordered: Kinds::NONE,
        graveyard_order: false,
        picked: false,
        given_statics: false,
        departed: false,
        resolutions: false,
        spells_they_were: false,
    };
    pub const ALL: Lookups = Lookups {
        kinds: Kinds::ALL,
        ordered: Kinds::ALL,
        graveyard_order: true,
        picked: true,
        given_statics: true,
        departed: true,
        resolutions: true,
        spells_they_were: true,
    };

    pub fn with(self, other: Lookups) -> Lookups {
        Lookups {
            kinds: self.kinds.with(other.kinds),
            ordered: self.ordered.with(other.ordered),
            graveyard_order: self.graveyard_order || other.graveyard_order,
            picked: self.picked || other.picked,
            given_statics: self.given_statics || other.given_statics,
            departed: self.departed || other.departed,
            resolutions: self.resolutions || other.resolutions,
            spells_they_were: self.spells_they_were || other.spells_they_were,
        }
    }
    /// Whether `other` looked up nothing more than this.
    pub fn covers(self, other: Lookups) -> bool {
        self.with(other) == self
    }

    /// Begins on this thread: forgets what was noted, and what was worked
    /// out and kept without being noted for this caller.
    pub fn begin() {
        crate::layers::forget_carried();
        Lookups::take();
    }
    /// From now on [`since`](crate::this_turn::ThisTurn::since) needs no
    /// note for this turn's events from the `from`th on: the caller takes
    /// them all into account.
    pub fn watch(from: usize) {
        NEW_FROM.with(|n| n.set(from));
    }
    /// What was looked up since this was last called; forgets it.
    pub fn take() -> Lookups {
        NOTED.with(|n| n.replace(Lookups::NONE))
    }
}

/// Whether an object has an effect of its own that applies in the layers
/// with the object's timestamp (rule 613.7a).
pub fn timed_effects(o: &GameObject) -> bool {
    o.suspected || o.bestowed || crate::layers::has_layer_static(&o.card)
}

thread_local! {
    static NOTED: Cell<Lookups> = const { Cell::new(Lookups::NONE) };
    static NEW_FROM: Cell<usize> = const { Cell::new(0) };
    static KEEPING: Cell<bool> = const { Cell::new(false) };
}

fn note(more: Lookups) {
    NOTED.with(|n| n.set(n.get().with(more)));
}

/// Where the events begin that needn't be noted (`Lookups::watch`).
pub(crate) fn new_from() -> usize {
    if KEEPING.with(Cell::get) {
        usize::MAX
    } else {
        NEW_FROM.with(Cell::get)
    }
}

/// `work_out()`, whose result is kept for later states (the layers'
/// `Carried`), where the events new now are old: they're all noted.
pub(crate) fn kept<R>(work_out: impl FnOnce() -> R) -> R {
    let was = KEEPING.with(|k| k.replace(true));
    let result = work_out();
    KEEPING.with(|k| k.set(was));
    result
}

/// `check()`, whose lookups say nothing about the game's results: none of
/// them is noted.
#[cfg(debug_assertions)]
pub(crate) fn unnoted<R>(check: impl FnOnce() -> R) -> R {
    let was = NOTED.with(Cell::get);
    let result = crate::layers::with_carried_aside(check);
    NOTED.with(|n| n.set(was));
    result
}

/// Events of these kinds are looked for, or, `in_order`, gone through in an
/// order that matters.
pub(crate) fn note_events(kinds: Kinds, in_order: bool) {
    note(Lookups {
        kinds,
        ordered: if in_order { kinds } else { Kinds::NONE },
        ..Lookups::NONE
    });
}

/// The order of a graveyard's cards is looked at.
pub(crate) fn note_graveyard_order() {
    note(Lookups {
        graveyard_order: true,
        ..Lookups::NONE
    });
}

/// The timestamp of an object without [`timed_effects`] is looked at.
pub(crate) fn note_given_static() {
    note(Lookups {
        given_statics: true,
        ..Lookups::NONE
    });
}

/// Everything that left this turn is gone through.
pub(crate) fn note_departed() {
    note(Lookups {
        departed: true,
        ..Lookups::NONE
    });
}

/// How many times an ability resolved this turn is looked at.
pub(crate) fn note_resolutions() {
    note(Lookups {
        resolutions: true,
        ..Lookups::NONE
    });
}

/// Which spell a permanent was is looked at.
pub(crate) fn note_spell_it_was() {
    note(Lookups {
        spells_they_were: true,
        ..Lookups::NONE
    });
}

/// Something is picked at random from a list.
pub(crate) fn note_pick() {
    note(Lookups {
        picked: true,
        ..Lookups::NONE
    });
}
