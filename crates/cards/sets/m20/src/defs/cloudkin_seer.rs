use crate::ids::CLOUDKIN_SEER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Cloudkin Seer: Flying
// When this creature enters, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CLOUDKIN_SEER,
        "Cloudkin Seer",
        "{2}{U}",
        &["Elemental", "Wizard"],
        2,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::triggered(Trigger::this_enters(), vec![], Effect::draw(1))
            .with_text("When this creature enters, draw a card."),
    )
}
