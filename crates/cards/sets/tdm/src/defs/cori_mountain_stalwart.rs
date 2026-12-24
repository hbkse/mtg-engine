use crate::helpers::*;
use crate::ids::CORI_MOUNTAIN_STALWART;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Cori Mountain Stalwart: Flurry — Whenever you cast your second spell each turn, this creature deals 2 damage to each opponent and you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CORI_MOUNTAIN_STALWART,
        "Cori Mountain Stalwart",
        "{1}{R}{W}",
        &["Human", "Monk"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::seq(vec![damage_each_opponent(2), Effect::gain_life(2)]),
        )
        .with_text("Flurry — Whenever you cast your second spell each turn, this creature deals 2 damage to each opponent and you gain 2 life."),
    )
}
