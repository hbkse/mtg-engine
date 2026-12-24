use crate::ids::BARRIER_OF_BONES;
use mtg_engine_core::ability::{Ability, Keyword::Defender};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Barrier of Bones: Defender
// When this creature enters, surveil 1. (Look at the top card of your library. You may put that card into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BARRIER_OF_BONES,
        "Barrier of Bones",
        "{B}",
        &["Skeleton", "Wall"],
        0,
        3,
    )
    .with_keywords(&[Defender])
    .with_ability(
        Ability::when_enters(Effect::surveil(1)).with_text("When this creature enters, surveil 1."),
    )
}
