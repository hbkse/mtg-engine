use crate::helpers::*;
use crate::ids::KANG_TEMPORAL_TYRANT;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Kang, Temporal Tyrant: Whenever Kang attacks, he connives. (Draw a card, then discard a card. If you discarded a nonland card, put a +1/+1 counter on this creature.)
// Whenever you draw your second card each turn, each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        KANG_TEMPORAL_TYRANT,
        "Kang, Temporal Tyrant",
        "{2}{U}{B}",
        &["Human", "Villain"],
        3,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered(Trigger::this_attacks(), vec![], Effect::connive())
            .with_text("Whenever Kang attacks, he connives."),
    )
    .with_ability(
        Ability::triggered(Trigger::draws(Who::You, Some(2)), vec![], drain(1)).with_text(
            "Whenever you draw your second card each turn, each opponent loses 1 life and you gain 1 life.",
        ),
    )
}
