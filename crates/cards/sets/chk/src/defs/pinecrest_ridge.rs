use crate::helpers::*;
use crate::ids::PINECREST_RIDGE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::mana::ManaType;
use mtg_engine_core::mana::ManaType::Colorless;

// Pinecrest Ridge: {T}: Add {C}.
// {T}: Add {R} or {G}. This land doesn't untap during your next untap step.
pub fn card() -> CardDefinition {
    CardDefinition::land(PINECREST_RIDGE, "Pinecrest Ridge")
        .with_ability(Ability::tap_for_mana(Colorless))
        .with_ability(slow_dual_mana(
            [ManaType::Red, ManaType::Green],
            "{T}: Add {R} or {G}. This land doesn't untap during your next untap step.",
        ))
}
