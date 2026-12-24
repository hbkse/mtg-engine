use crate::ids::APEX_DEVASTATOR;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;

// Apex Devastator: Cascade, cascade, cascade, cascade (When you cast this spell, exile cards from the top of your library until you exile a nonland card that costs less. You may cast it without paying its mana cost. Put the exiled cards on the bottom in a random order. Multiple instances of cascade each trigger separately.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APEX_DEVASTATOR,
        "Apex Devastator",
        "{8}{G}{G}",
        &["Chimera", "Hydra"],
        10,
        10,
    )
    // Rule 702.85c: each instance triggers separately.
    .with_ability(Ability::cascade())
    .with_ability(Ability::cascade())
    .with_ability(Ability::cascade())
    .with_ability(Ability::cascade())
}
