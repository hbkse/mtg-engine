use crate::helpers::*;
use crate::ids::VIAL_SMASHER_GLEEFUL_GRENADIER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Vial Smasher, Gleeful Grenadier: Whenever another outlaw you control enters, Vial Smasher deals 1 damage to target opponent. (Assassins, Mercenaries, Pirates, Rogues, and Warlocks are outlaws.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VIAL_SMASHER_GLEEFUL_GRENADIER,
        "Vial Smasher, Gleeful Grenadier",
        "{B}{R}",
        &["Goblin", "Mercenary"],
        3,
        2,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::enters(outlaws_you_control().other()),
            vec![TargetSpec::opponent()],
            Effect::damage(1, 0),
        )
        .with_text("Whenever another outlaw you control enters, Vial Smasher deals 1 damage to target opponent."),
    )
}
