use crate::ids::ARCHIVIST_OF_OGHMA;
use mtg_engine_core::ability::{Ability, Keyword, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Archivist of Oghma: Flash
// Whenever an opponent searches their library, you gain 1 life and draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARCHIVIST_OF_OGHMA,
        "Archivist of Oghma",
        "{1}{W}",
        &["Halfling", "Cleric"],
        2,
        2,
    )
    .with_keywords(&[Keyword::Flash])
    .with_ability(
        Ability::triggered(
            Trigger::searches_library(Who::Opponent, true),
            vec![],
            Effect::seq(vec![Effect::gain_life(1), Effect::draw(1)]),
        )
        .with_text("Whenever an opponent searches their library, you gain 1 life and draw a card."),
    )
}
