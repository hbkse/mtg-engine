use crate::ids::SURVEILLING_SPRITE;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Surveilling Sprite: Flying
// When this creature dies, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SURVEILLING_SPRITE,
        "Surveilling Sprite",
        "{1}{U}",
        &["Faerie", "Rogue"],
        1,
        1,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::triggered(
            Trigger::this_dies(),
            vec![],
            Effect::Optional {
                effect: Box::new(Effect::draw(1)),
            },
        )
        .with_text("When this creature dies, you may draw a card."),
    )
}
