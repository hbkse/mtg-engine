use crate::ids::SKYSCANNER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::{CardDefinition, CardType::Artifact};
use mtg_engine_core::effect::Effect;

// Skyscanner: Flying
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SKYSCANNER, "Skyscanner", "{3}", &["Thopter"], 1, 1)
        .also_type(Artifact)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this creature enters, draw a card."),
        )
}
