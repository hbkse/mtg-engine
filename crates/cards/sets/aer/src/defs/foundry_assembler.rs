use crate::ids::FOUNDRY_ASSEMBLER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;

// Foundry Assembler: Improvise (Your artifacts can help cast this spell. Each artifact you tap after you're done activating mana abilities pays for {1}.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FOUNDRY_ASSEMBLER,
        "Foundry Assembler",
        "{5}",
        &["Assembly-Worker"],
        3,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(Ability::improvise())
}
