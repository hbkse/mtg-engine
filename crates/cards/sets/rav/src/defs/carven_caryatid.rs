use crate::ids::CARVEN_CARYATID;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Carven Caryatid: Defender (This creature can't attack.)
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CARVEN_CARYATID,
        "Carven Caryatid",
        "{1}{G}{G}",
        &["Spirit"],
        2,
        5,
    )
    .with_keywords(&[Keyword::Defender])
    .with_ability(
        Ability::when_enters(Effect::draw(1)).with_text("When this creature enters, draw a card."),
    )
}
