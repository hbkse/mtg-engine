use crate::ids::RADIANTS_DRAGOONS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Radiant's Dragoons: Echo {3}{W} (At the beginning of your upkeep, if this came under your control since the beginning of your last upkeep, sacrifice it unless you pay its echo cost.)
// When this creature enters, you gain 5 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RADIANTS_DRAGOONS,
        "Radiant's Dragoons",
        "{3}{W}",
        &["Human", "Soldier"],
        2,
        5,
    )
    .with_ability(Ability::echo("{3}{W}"))
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(5))
            .with_text("When this creature enters, you gain 5 life."),
    )
}
