use crate::helpers::*;
use crate::ids::TALISMAN_OF_PROGRESS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Talisman of Progress: {T}: Add {C}.
// {T}: Add {W} or {U}. This artifact deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TALISMAN_OF_PROGRESS, "Talisman of Progress", "{2}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::White, ManaType::Blue]))
}
