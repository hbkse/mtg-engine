use crate::ids::INSPIRING_OVERSEER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Inspiring Overseer: Flying. When this creature enters, you gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        INSPIRING_OVERSEER,
        "Inspiring Overseer",
        "{2}{W}",
        &["Angel", "Cleric"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]))
            .with_text("When this creature enters, you gain 1 life and draw a card."),
    )
}
