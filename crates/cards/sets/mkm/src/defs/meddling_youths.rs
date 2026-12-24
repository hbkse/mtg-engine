use crate::ids::MEDDLING_YOUTHS;
use mtg_engine_core::ability::{Ability, Keyword::Haste, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Meddling Youths: Haste
// Whenever you attack with three or more creatures, investigate. (Create a Clue token. It's an artifact with "{2}, Sacrifice this token: Draw a card.")
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MEDDLING_YOUTHS,
        "Meddling Youths",
        "{3}{R}{W}",
        &["Human", "Detective"],
        4,
        5,
    )
    .with_keywords(&[Haste])
    .with_ability(
        Ability::triggered(Trigger::attack(Who::You, 3), vec![], Effect::investigate())
            .with_text("Whenever you attack with three or more creatures, investigate."),
    )
}
