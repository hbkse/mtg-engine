use crate::ids::GALADHRIM_GUIDE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Galadhrim Guide: When this creature enters, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        GALADHRIM_GUIDE,
        "Galadhrim Guide",
        "{3}{G}",
        &["Elf", "Scout"],
        3,
        4,
    )
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::scry(2))
            .with_text("When this creature enters, scry 2."),
    )
}
