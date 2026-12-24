use crate::ids::DEVOUT_MONK;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Devout Monk: When this creature enters, you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DEVOUT_MONK,
        "Devout Monk",
        "{W}",
        &["Human", "Monk", "Cleric"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(1))
            .with_text("When this creature enters, you gain 1 life."),
    )
}
