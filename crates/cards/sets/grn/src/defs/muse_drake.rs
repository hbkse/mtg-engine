use crate::ids::MUSE_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Muse Drake: Flying
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MUSE_DRAKE, "Muse Drake", "{3}{U}", &["Drake"], 1, 3)
        .with_keywords(&[Flying])
        .with_ability(
            Ability::when_enters(Effect::draw(1))
                .with_text("When this creature enters, draw a card."),
        )
}
