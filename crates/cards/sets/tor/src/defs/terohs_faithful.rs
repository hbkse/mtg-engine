use crate::ids::TEROHS_FAITHFUL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Teroh's Faithful: When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TEROHS_FAITHFUL,
        "Teroh's Faithful",
        "{3}{W}",
        &["Human", "Cleric"],
        1,
        4,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
}
