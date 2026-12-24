use crate::ids::CLOUDBLAZER;
use mtg_engine_core::ability::{Ability, Keyword::*};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cloudblazer: Flying. When this creature enters, you gain 2 life and draw two cards.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDBLAZER,
        "Cloudblazer",
        "{3}{W}{U}",
        &["Human", "Scout"],
        2,
        2,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::seq(vec![Effect::gain_life(2), Effect::draw(2)]))
            .with_text("When this creature enters, you gain 2 life and draw two cards."),
    )
}
