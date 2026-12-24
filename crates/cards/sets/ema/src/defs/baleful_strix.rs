use crate::ids::BALEFUL_STRIX;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;

// Baleful Strix: Flying, deathtouch
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BALEFUL_STRIX, "Baleful Strix", "{U}{B}", &["Bird"], 1, 1)
        .also_type(CardType::Artifact)
        .with_keywords(&[Keyword::Flying, Keyword::Deathtouch])
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this creature enters, draw a card."),
        )
}
