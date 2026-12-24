use crate::helpers::*;
use crate::ids::NOMAD_DECOY;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Nomad Decoy: {W}, {T}: Tap target creature.
// Threshold — {W}{W}, {T}: Tap two target creatures. Activate only if there are seven or more cards in your graveyard.
pub fn card() -> CardDefinition {
    CardDefinition::creature(NOMAD_DECOY, "Nomad Decoy", "{2}{W}", &["Human", "Nomad"], 1, 2)
    .with_ability(Ability::activated(vec![mana("{W}"), Cost::Tap], vec![TargetSpec::creature()], Effect::Tap(Objects::Target(0))).with_text("{W}, {T}: Tap target creature."))
    .with_ability(threshold_activated(vec![mana("{W}{W}"), Cost::Tap], vec![TargetSpec::creature(), TargetSpec::creature()], Effect::Tap(Objects::EachTarget)).with_text("Threshold — {W}{W}, {T}: Tap two target creatures. Activate only if there are seven or more cards in your graveyard."))
}
