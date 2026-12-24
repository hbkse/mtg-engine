use crate::helpers::*;
use crate::ids::KARPLUSAN_FOREST;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType::*;

// Karplusan Forest: {T}: Add {C}.
// {T}: Add {R} or {G}. This land deals 1 damage to you.
pub fn card() -> CardDefinition {
    CardDefinition::land(KARPLUSAN_FOREST, "Karplusan Forest")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(pain_land_mana([Red, Green]))
}
