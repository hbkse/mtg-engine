use crate::helpers::*;
use crate::ids::STERN_LESSON;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Stern Lesson: Draw two cards, then discard a card. Create a tapped Powerstone token. (It's an artifact with "{T}: Add {C}. This mana can't be spent to cast a nonartifact spell.")
pub fn card() -> CardDefinition {
    CardDefinition::instant(STERN_LESSON, "Stern Lesson", "{2}{U}").spell(
        vec![],
        Effect::seq(vec![Effect::draw(2), discard(1), create_powerstones(1)]),
    )
}
