use crate::helpers::*;
use crate::ids::TALISMAN_OF_CREATIVITY;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::mana::ManaType;

// Talisman of Creativity: {T}: Add {C}.
// {T}: Add {U} or {R}. This artifact deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(TALISMAN_OF_CREATIVITY, "Talisman of Creativity", "{2}")
        .with_ability(Ability::tap_for_mana(ManaType::Colorless))
        .with_ability(pain_land_mana([ManaType::Blue, ManaType::Red]))
}
