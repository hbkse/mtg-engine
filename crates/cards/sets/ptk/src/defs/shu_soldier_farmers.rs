use crate::ids::SHU_SOLDIER_FARMERS;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shu Soldier-Farmers: When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHU_SOLDIER_FARMERS,
        "Shu Soldier-Farmers",
        "{4}{W}",
        &["Human", "Soldier"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
}
