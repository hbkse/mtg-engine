//! Expend (rule 700.14): "whenever you expend N" is a trigger on casting a
//! spell (`EventKind::SpellCast`, rule 601.2i) with
//! `EventPredicate::Expend(N)`: the caster's mana spent to cast spells this
//! turn (each `SpellCast`'s `mana_spent`, 601.2h) went from below N to N or
//! more paying that spell's cost. Nothing in the engine knows about it beyond
//! that predicate. The trigger is about the spell and its caster like any cast
//! trigger.

use crate::ability::{Trigger, Who};
use crate::event::{EventFilter, EventKind, EventPredicate};

impl Trigger {
    /// "Whenever [who] expend(s) N" (rule 700.14).
    pub fn expend(who: Who, n: u32) -> Trigger {
        Trigger::On(
            EventFilter::new(EventKind::SpellCast)
                .by(who)
                .with(EventPredicate::Expend(n)),
        )
    }
}
