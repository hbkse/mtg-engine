use crate::helpers::*;
use crate::ids::TAL_SHIAR_ANALYST;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};

// Tal Shiar Analyst: {T}: This creature deals 1 damage to each opponent.
// Whenever you cast a noncreature spell, untap this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TAL_SHIAR_ANALYST,
        "Tal Shiar Analyst",
        "{2}{R}",
        &["Romulan", "Scientist"],
        3,
        2,
    )
    .with_ability(
        Ability::activated(vec![Cost::Tap], vec![], damage_each_opponent(1))
            .with_text("{T}: This creature deals 1 damage to each opponent."),
    )
    .with_ability(
        Ability::triggered(
            Trigger::casts(Who::You, noncreature_spell()),
            vec![],
            Effect::Untap(Objects::This),
        )
        .with_text("Whenever you cast a noncreature spell, untap this creature."),
    )
}
