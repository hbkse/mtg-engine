use crate::ids::JORI_EN_RUIN_DIVER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Jori En, Ruin Diver: Whenever you cast your second spell each turn, draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        JORI_EN_RUIN_DIVER,
        "Jori En, Ruin Diver",
        "{1}{U}{R}",
        &["Merfolk", "Wizard"],
        2,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::casts_nth(Who::You, ObjectFilter::spell(), 2),
            vec![],
            Effect::draw(1),
        )
        .with_text("Whenever you cast your second spell each turn, draw a card."),
    )
}
