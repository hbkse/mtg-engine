//! Bloodthirst (rule 702.54): a static ability, built from
//! `StaticAbility::EntersWithCounters` on the permanent itself with a
//! `Condition::Happened` (an opponent was dealt damage this turn), judged
//! for its controller as it enters (614.1c); nothing in the engine knows
//! about it. Each instance is its own replacement effect, so several apply
//! separately (702.54c). An effect that gives a spell bloodthirst ("it
//! gains bloodthirst 3") gives the permanent it becomes the same ability
//! (400.7a), as any granted "enters with" ability.

use crate::ability::{Ability, StaticAbility, Who};
use crate::effect::{Amount, Condition};
use crate::event::{EventFilter, Window};
use crate::object::CounterKind;
use crate::target::ObjectFilter;

impl Ability {
    /// Bloodthirst N (rule 702.54a): "If an opponent was dealt damage this
    /// turn, this permanent enters with N +1/+1 counters on it."
    pub fn bloodthirst(n: i32) -> Ability {
        Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::Fixed(n),
            condition: Some(Condition::Happened {
                event: EventFilter::player_dealt_damage(Who::Opponent, None),
                window: Window::ThisTurn,
            }),
        })
    }

    /// Bloodthirst X (rule 702.54b): "This permanent enters with X +1/+1
    /// counters on it, where X is the total damage your opponents have been
    /// dealt this turn."
    pub fn bloodthirst_x() -> Ability {
        Ability::Static(StaticAbility::EntersWithCounters {
            filter: ObjectFilter::attached_self(),
            counter: CounterKind::PlusOnePlusOne,
            count: Amount::SumEvents {
                event: EventFilter::player_dealt_damage(Who::Opponent, None),
                window: Window::ThisTurn,
            },
            condition: None,
        })
    }
}
