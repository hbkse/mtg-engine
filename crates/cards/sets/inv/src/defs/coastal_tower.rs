use crate::ids::COASTAL_TOWER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Coastal Tower: This land enters tapped.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(COASTAL_TOWER, "Coastal Tower")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue]))
}
