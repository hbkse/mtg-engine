use crate::ids::TEMPLE_ACOLYTE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Temple Acolyte: When this creature enters, you gain 3 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEMPLE_ACOLYTE,
        "Temple Acolyte",
        "{1}{W}",
        &["Human", "Cleric"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(3))
            .with_text("When this creature enters, you gain 3 life."),
    )
}
