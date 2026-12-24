use crate::ids::BYWAY_COURIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Byway Courier: When this creature dies, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BYWAY_COURIER,
        "Byway Courier",
        "{2}{G}",
        &["Human", "Scout"],
        3,
        2,
    )
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::investigate())
            .with_text("When this creature dies, investigate."),
    )
}
