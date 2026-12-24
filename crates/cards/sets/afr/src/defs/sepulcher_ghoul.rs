use crate::helpers::creatures_you_control;
use crate::ids::SEPULCHER_GHOUL;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Sepulcher Ghoul: Sacrifice another creature: This creature gets +2/+2 until end of turn. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SEPULCHER_GHOUL, "Sepulcher Ghoul", "{1}{B}", &["Zombie"], 2, 1).with_ability(
        Ability::activated_once_per_turn(
            vec![Cost::SacrificeMatching(creatures_you_control().other())],
            vec![],
            Effect::pump_self(2, 2),
        )
        .with_text("Sacrifice another creature: This creature gets +2/+2 until end of turn. Activate only once each turn."),
    )
}
