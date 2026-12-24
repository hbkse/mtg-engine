use crate::ids::MEANDERING_RIVER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Meandering River: This land enters tapped.
// {T}: Add {W} or {U}.
pub fn card() -> CardDefinition {
    CardDefinition::land(MEANDERING_RIVER, "Meandering River")
        .with_ability(Ability::enters_tapped())
        .with_ability(Ability::tap_for_mana_of_choice(&[White, Blue]))
}
