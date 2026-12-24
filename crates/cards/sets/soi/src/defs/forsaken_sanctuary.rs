use crate::ids::FORSAKEN_SANCTUARY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Forsaken Sanctuary: This land enters tapped.
// {T}: Add {W} or {B}.
pub fn card() -> CardDefinition {
    CardDefinition::land(FORSAKEN_SANCTUARY, "Forsaken Sanctuary")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Black]))
}
