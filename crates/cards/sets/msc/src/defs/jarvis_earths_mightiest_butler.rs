use crate::ids::JARVIS_EARTHS_MIGHTIEST_BUTLER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Jarvis, Earth's Mightiest Butler: Whenever you cast a Hero spell, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JARVIS_EARTHS_MIGHTIEST_BUTLER,
        "Jarvis, Earth's Mightiest Butler",
        "{2}{U}",
        &["Human", "Advisor"],
        1,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().subtype("Hero")),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a Hero spell, draw a card."),
    )
}
