use crate::helpers::*;
use crate::ids::TALISMAN_OF_INDULGENCE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;

// Talisman of Indulgence: {T}: Add {C}.
// {T}: Add {B} or {R}. This artifact deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TALISMAN_OF_INDULGENCE, "Talisman of Indulgence", "{2}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::Black, ManaType::Red]))
}
