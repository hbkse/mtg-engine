use crate::helpers::*;
use crate::ids::YAVIMAYA_COAST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Yavimaya Coast: {T}: Add {C}.
// {T}: Add {G} or {U}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(YAVIMAYA_COAST, "Yavimaya Coast")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(pain_land_mana([Green, Blue]))
}
