use crate::helpers::*;
use crate::ids::WATERVEIL_CAVERN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::mana::ManaType::Colorless;

// Waterveil Cavern: {T}: Add {C}.
// {T}: Add {U} or {B}. This land doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::land(WATERVEIL_CAVERN, "Waterveil Cavern")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(slow_dual_mana(
            [ManaType::Blue, ManaType::Black],
            "{T}: Add {U} or {B}. This land doesn't untap during your next untap step.",
        ))
}
