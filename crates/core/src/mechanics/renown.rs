//! Renown (rule 702.112): a triggered ability with an intervening "if"
//! clause (603.4), built from `Trigger::this_deals_combat_damage_to_player`,
//! +1/+1 counters and `Effect::BecomeRenowned`. Renowned is a designation
//! of the permanent (`GameObject::renowned`, 702.112b), gone when it leaves
//! the battlefield (a new object then, 400.7), which filters ask about with
//! `ObjectFilter::renowned` ("as long as this creature is renowned", "if
//! it's renowned"); becoming renowned is an event
//! (`GameEvent::BecameRenowned`, `Trigger::becomes_renowned`). Several
//! instances each trigger, and the first to resolve makes the creature
//! renowned, so the rest do nothing (702.112c).

use crate::ability::{Ability, Trigger};
use crate::effect::{Amount, Condition, Effect, Objects};
use crate::event::{EventFilter, EventKind};
use crate::object::CounterKind;
use crate::target::ObjectFilter;

impl Ability {
    /// Renown N (rule 702.112a): "When this creature deals combat damage to
    /// a player, if it isn't renowned, put N +1/+1 counters on it and it
    /// becomes renowned."
    pub fn renown(n: i32) -> Ability {
        let counters = match n {
            1 => "a +1/+1 counter".to_string(),
            _ => format!("{} +1/+1 counters", super::number_word(n)),
        };
        Self::triggered_if(
            Trigger::this_deals_combat_damage_to_player(),
            Condition::Matches {
                what: Objects::This,
                filter: ObjectFilter::permanent().renowned(false),
            },
            vec![],
            Effect::seq(vec![
                Effect::PutCounters {
                    on: Objects::This,
                    counter: CounterKind::PlusOnePlusOne,
                    count: Amount::Fixed(n),
                },
                Effect::BecomeRenowned(Objects::This),
            ]),
        )
        .with_text(&format!(
            "Renown {n} (When this creature deals combat damage to a player, if it isn't renowned, put {counters} on it and it becomes renowned.)"
        ))
    }
}

impl Trigger {
    /// "When(ever) [filter] becomes renowned" (rule 702.112a): the
    /// permanent is the extra object.
    pub fn becomes_renowned(what: ObjectFilter) -> Trigger {
        Trigger::On(EventFilter::new(EventKind::BecameRenowned).object(what))
    }
}
