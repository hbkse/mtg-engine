use crate::ids::PELAKKA_WURM;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Pelakka Wurm: Trample. When this creature enters, you gain 7 life. When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PELAKKA_WURM,
        "Pelakka Wurm",
        "{4}{G}{G}{G}",
        &["Wurm"],
        7,
        7,
    )
    .with_keywords(&[Trample])
    .with_ability(
        Ability::when_enters(Effect::gain_life(7))
            .with_text("When this creature enters, you gain 7 life."),
    )
    .with_ability(
        Ability::when_dies(Effect::draw(1)).with_text("When this creature dies, draw a card."),
    )
}
