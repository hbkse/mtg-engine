use crate::ids::ITHILIEN_KINGFISHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Ithilien Kingfisher: Flying
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ITHILIEN_KINGFISHER,
        "Ithilien Kingfisher",
        "{2}{U}",
        &["Bird"],
        2,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
            .with_text("When this creature dies, draw a card."),
    )
}
