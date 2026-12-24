use crate::ids::TANUFEL_RIMESPEAKER;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Tanufel Rimespeaker: Whenever you cast a spell with mana value 4 or greater, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TANUFEL_RIMESPEAKER,
        "Tanufel Rimespeaker",
        "{3}{U}",
        &["Elemental", "Wizard"],
        2,
        4,
    )
    .with_ability(
        Ability::triggered(
            Trigger::you_cast(ObjectFilter::spell().min_mana_value(4)),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast a spell with mana value 4 or greater, draw a card."),
    )
}
