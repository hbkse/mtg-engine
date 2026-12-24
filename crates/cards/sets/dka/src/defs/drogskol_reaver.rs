use crate::ids::DROGSKOL_REAVER;
use mtg_engine_core::ability::{Ability, Keyword::*, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Drogskol Reaver: Flying. Double strike. Lifelink. Whenever you gain life, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DROGSKOL_REAVER,
        "Drogskol Reaver",
        "{5}{W}{U}",
        &["Spirit"],
        3,
        5,
    )
    .with_keywords(&[Flying, DoubleStrike, Lifelink])
    .with_ability(
        Ability::triggered(
            Trigger::gains_life(Who::You, false),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you gain life, draw a card."),
    )
}
