use crate::ids::CEPHALID_SNITCH;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::TargetSpec;

// Cephalid Snitch: Sacrifice this creature: Target creature loses protection from black until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CEPHALID_SNITCH, "Cephalid Snitch", "{1}{U}", &["Octopus", "Wizard"], 1, 1)
    .with_ability(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::creature()], Effect::lose_protection_from(Objects::Target(0), Color::Black)).with_text("Sacrifice this creature: Target creature loses protection from black until end of turn."))
}
