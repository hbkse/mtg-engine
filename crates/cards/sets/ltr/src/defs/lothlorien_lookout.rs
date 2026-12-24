use crate::ids::LOTHLORIEN_LOOKOUT;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Lothlórien Lookout: Whenever this creature attacks, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LOTHLORIEN_LOOKOUT,
        "Lothlórien Lookout",
        "{1}{G}",
        &["Elf", "Scout"],
        1,
        3,
    )
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::scry(1))
            .with_text("Whenever this creature attacks, scry 1."),
    )
}
