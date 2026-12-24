use crate::helpers::*;
use crate::ids::APHETTO_RUNECASTER;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::event::*;
use mtg_engine_core::target::*;

// Aphetto Runecaster: Whenever a permanent is turned face up, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APHETTO_RUNECASTER,
        "Aphetto Runecaster",
        "{3}{U}",
        &["Human", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::On(
                EventFilter::new(EventKind::TurnedFaceUp).object(ObjectFilter::permanent()),
            ),
            vec![],
            may(Effect::draw(1)),
        )
        .with_text("Whenever a permanent is turned face up, you may draw a card."),
    )
}
