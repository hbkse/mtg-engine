use crate::helpers::*;
use crate::ids::BATTLEWISE_HOPLITE;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Battlewise Hoplite: Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature, then scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BATTLEWISE_HOPLITE,
        "Battlewise Hoplite",
        "{W}{U}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, ObjectFilter::spell().targeting_source()),
            vec![],
            Effect::seq(vec![plus_one_counter(Objects::This), Effect::scry(1)]),
        )
        .with_text("Heroic — Whenever you cast a spell that targets this creature, put a +1/+1 counter on this creature, then scry 1. (To scry 1, look at the top card of your library, then you may put that card on the bottom.)"),
    )
}
