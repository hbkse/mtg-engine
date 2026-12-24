use crate::ids::SPIRITUAL_GUARDIAN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spiritual Guardian: When this creature enters, you gain 4 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SPIRITUAL_GUARDIAN,
        "Spiritual Guardian",
        "{3}{W}{W}",
        &["Spirit"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::gain_life(4))
            .with_text("When this creature enters, you gain 4 life."),
    )
}
