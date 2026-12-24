use crate::ids::MESSENGER_FALCONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Messenger Falcons: Flying
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MESSENGER_FALCONS,
        "Messenger Falcons",
        "{2}{G/U}{W}",
        &["Bird"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
