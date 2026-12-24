use crate::helpers::*;
use crate::ids::POISED_PRACTITIONER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Poised Practitioner: Flurry — Whenever you cast your second spell each turn, put a +1/+1 counter on this creature. Scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        POISED_PRACTITIONER,
        "Poised Practitioner",
        "{2}{W}",
        &["Human", "Monk"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![plus_one(Objects::This, 1), Effect::scry(1)]),
        )
        .with_text(
            "Flurry — Whenever you cast your second spell each turn, put a +1/+1 counter on this creature. Scry 1.",
        ),
    )
}
