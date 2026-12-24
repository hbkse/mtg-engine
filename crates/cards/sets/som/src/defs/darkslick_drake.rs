use crate::ids::DARKSLICK_DRAKE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Darkslick Drake: Flying
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DARKSLICK_DRAKE,
        "Darkslick Drake",
        "{2}{U}{U}",
        &["Phyrexian", "Drake"],
        2,
        4,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
            .with_text("When this creature dies, draw a card."),
    )
}
