use crate::ids::AVEN_FISHER;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Aven Fisher: Flying (This creature can't be blocked except by creatures with flying or reach.)
// When this creature dies, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        AVEN_FISHER,
        "Aven Fisher",
        "{3}{U}",
        &["Bird", "Soldier"],
        2,
        2,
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
