use crate::helpers::*;
use crate::ids::IRIDESCENT_VINELASHER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Iridescent Vinelasher: Offspring {2} (You may pay an additional {2} as you cast this spell. If you do, when this creature enters, create a 1/1 token copy of it.)
// Landfall — Whenever a land you control enters, this creature deals 1 damage to target opponent.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        IRIDESCENT_VINELASHER,
        "Iridescent Vinelasher",
        "{B}",
        &["Lizard", "Assassin"],
        1,
        2,
    )
    .offspring("{2}")
    .with_ability(
        Ability::triggered(landfall(), vec![TargetSpec::opponent()], Effect::damage(1, 0))
            .with_text("Landfall — Whenever a land you control enters, this creature deals 1 damage to target opponent."),
    )
}
