use crate::ids::THAUMATURGES_FAMILIAR;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Thaumaturge's Familiar: Flying
// When this creature enters, scry 1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THAUMATURGES_FAMILIAR,
        "Thaumaturge's Familiar",
        "{3}",
        &["Bird"],
        1,
        3,
    )
    .also_type(CardType::Artifact)
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::scry(1)).with_text("When this creature enters, scry 1."),
    )
}
