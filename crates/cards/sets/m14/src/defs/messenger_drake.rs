use crate::ids::MESSENGER_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Messenger Drake: Flying
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MESSENGER_DRAKE,
        "Messenger Drake",
        "{3}{U}{U}",
        &["Drake"],
        3,
        3,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
            .with_text("When this creature dies, draw a card."),
    )
}
