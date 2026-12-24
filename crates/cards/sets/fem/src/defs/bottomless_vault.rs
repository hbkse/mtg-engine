use crate::helpers::*;
use crate::ids::BOTTOMLESS_VAULT;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Bottomless Vault: This land enters tapped.
// You may choose not to untap this land during your untap step.
// At the beginning of your upkeep, if this land is tapped, put a storage counter on it.
// {T}, Remove any number of storage counters from this land: Add {B} for each storage counter removed this way.
pub fn card() -> CardDefinition {
    storage_land(
        CardDefinition::land(BOTTOMLESS_VAULT, "Bottomless Vault")
            .with_ability(Ability::enters_tapped()),
        ManaType::Black,
    )
}
