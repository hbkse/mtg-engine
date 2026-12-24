use crate::ids::WALL_OF_OMENS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Wall of Omens: Defender
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WALL_OF_OMENS, "Wall of Omens", "{1}{W}", &["Wall"], 0, 4)
        .with_keywords(&[Keyword::Defender])
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this creature enters, draw a card."),
        )
}
