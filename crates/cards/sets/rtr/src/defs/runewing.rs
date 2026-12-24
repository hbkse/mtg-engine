use crate::ids::RUNEWING;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Runewing: Flying
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(RUNEWING, "Runewing", "{3}{U}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
        )
}
