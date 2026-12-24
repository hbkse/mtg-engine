use crate::ids::SILVERBACK_SHAMAN;
use mtg_engine_core::ability::{Ability, Keyword::Trample};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Silverback Shaman: Trample
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SILVERBACK_SHAMAN,
        "Silverback Shaman",
        "{3}{G}{G}",
        &["Ape", "Shaman"],
        5,
        4,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
    )
}
