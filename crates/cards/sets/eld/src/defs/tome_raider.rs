use crate::ids::TOME_RAIDER;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tome Raider: Flying
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TOME_RAIDER, "Tome Raider", "{2}{U}", &["Faerie"], 1, 1)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this creature enters, draw a card."),
        )
}
