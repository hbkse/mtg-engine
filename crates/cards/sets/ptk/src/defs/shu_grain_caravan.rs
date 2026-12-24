use crate::ids::SHU_GRAIN_CARAVAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Shu Grain Caravan: When this creature enters, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SHU_GRAIN_CARAVAN,
        "Shu Grain Caravan",
        "{2}{W}",
        &["Human", "Soldier"],
        2,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(2))
            .with_text("When this creature enters, you gain 2 life."),
    )
}
