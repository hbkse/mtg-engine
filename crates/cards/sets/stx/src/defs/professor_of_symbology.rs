use crate::ids::PROFESSOR_OF_SYMBOLOGY;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Professor of Symbology: When this creature enters, learn. (You may reveal a Lesson card you own from outside the game and put it into your hand, or discard a card to draw a card.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PROFESSOR_OF_SYMBOLOGY,
        "Professor of Symbology",
        "{1}{W}",
        &["Kor", "Cleric"],
        2,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::learn()).with_text("When this creature enters, learn."),
    )
}
