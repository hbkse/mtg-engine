use crate::helpers::*;
use crate::ids::RAZZLE_DAZZLER;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Razzle-Dazzler: Whenever you cast your second spell each turn, put a +1/+1 counter on this creature. It can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAZZLE_DAZZLER,
        "Razzle-Dazzler",
        "{1}{U}",
        &["Human", "Wizard"],
        1,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::restrict(Objects::This, Restriction::CantBeBlocked),
            ]),
        )
        .with_text("Whenever you cast your second spell each turn, put a +1/+1 counter on this creature. It can't be blocked this turn."),
    )
}
