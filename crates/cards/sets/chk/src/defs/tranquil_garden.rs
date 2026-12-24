use crate::helpers::*;
use crate::ids::TRANQUIL_GARDEN;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::mana::ManaType::Colorless;

// Tranquil Garden: {T}: Add {C}.
// {T}: Add {G} or {W}. This land doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::land(TRANQUIL_GARDEN, "Tranquil Garden")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(slow_dual_mana(
            [ManaType::Green, ManaType::White],
            "{T}: Add {G} or {W}. This land doesn't untap during your next untap step.",
        ))
}
