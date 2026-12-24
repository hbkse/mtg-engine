use crate::ids::KINGFISHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kingfisher: Flying
// When this creature dies, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KINGFISHER, "Kingfisher", "{3}{U}", &["Bird"], 2, 2)
        .with_keywords(&[Keyword::Flying])
        .with_ability(
            Ability::triggered(Trigger::this_dies(), vec![], Effect::draw(1))
                .with_text("When this creature dies, draw a card."),
        )
}
