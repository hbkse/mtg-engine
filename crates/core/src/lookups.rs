//! What was looked up of the parts of the state that nearly always nothing
//! asks about: this turn's events, the order of things that are only
//! collections, and which step it is.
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
use crate::state::GameState;
use crate::turn::Step;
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

/// A set of steps.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Steps(u16);

impl Steps {
    pub const NONE: Steps = Steps(0);
    pub const ALL: Steps = Steps(u16::MAX);

    fn where_so(holds: impl Fn(Step) -> bool) -> Steps {
        // Every step, in the order of a turn.
        let steps = std::iter::successors(Some(Step::Untap), |step| step.next());
        Steps(
            steps
                .filter(|step| holds(*step))
                .map(|step| 1 << step as u16)
                .sum(),
        )
    }
    pub fn of(step: Step) -> Steps {
        Steps(1 << step as u16)
    }
    pub fn has(self, step: Step) -> bool {
        self.meets(Steps::of(step))
    }
    /// Whether some step is in both.
    pub fn meets(self, other: Steps) -> bool {
        self.0 & other.0 != 0
    }
    pub fn with(self, other: Steps) -> Steps {
        Steps(self.0 | other.0)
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
    /// Which step it is, in a main phase: the steps something would have
    /// gone otherwise in, had it been one of them instead of the precombat
    /// main phase, and instead of a postcombat one. (Not noted: what a
    /// main phase only allows, such as casting a sorcery.)
    pub not_as_in_main: [Steps; 2],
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
        not_as_in_main: [Steps::NONE; 2],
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
        not_as_in_main: [Steps::ALL; 2],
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
            not_as_in_main: [0, 1].map(|i| self.not_as_in_main[i].with(other.not_as_in_main[i])),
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

/// `answer` of the step it is now, noted.
pub(crate) fn step_now<R: PartialEq>(s: &GameState, answer: impl Fn(Step) -> R) -> R {
    let now = answer(s.turn.step);
    if s.turn.step.is_main() {
        let others = Steps::where_so(|step| answer(step) != now);
        let mut not_as_in_main = [Steps::NONE; 2];
        not_as_in_main[usize::from(s.turn.step == Step::PostcombatMain)] = others;
        note(Lookups {
            not_as_in_main,
            ..Lookups::NONE
        });
    }
    now
}

/// Whether something was done in a main phase is looked at afterwards.
pub(crate) fn note_steps() {
    note(Lookups {
        not_as_in_main: [Steps::ALL; 2],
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
