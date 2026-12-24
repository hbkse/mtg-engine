use crate::helpers::*;
use crate::ids::BENEVOLENT_BODYGUARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Benevolent Bodyguard: Sacrifice this creature: Target creature you control gains protection from the color of your choice until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BENEVOLENT_BODYGUARD, "Benevolent Bodyguard", "{W}", &["Human", "Cleric"], 1, 1)
    .with_ability(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::object(creatures_you_control())], gains_protection_from_chosen_color(Objects::Target(0))).with_text("Sacrifice this creature: Target creature you control gains protection from the color of your choice until end of turn."))
}
