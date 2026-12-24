use crate::ids::MERCADIAN_ATLAS;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, EventKind, Window};

// Mercadian Atlas: At the beginning of your end step, if you didn't play a land this turn, you may draw a card.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(MERCADIAN_ATLAS, "Mercadian Atlas", "{5}")
        .with_subtypes(&["Book"])
        .with_ability(
            Ability::triggered_if(
                Trigger::your_end_step(),
                // Rules 603.4 / 305.1: putting a land onto the battlefield
                // isn't playing one.
                Condition::Not(Box::new(Condition::Happened {
                    event: EventFilter::new(EventKind::LandPlayed).by(Who::You),
                    window: Window::ThisTurn,
                })),
                vec![],
                Effect::Optional {
                    effect: Box::new(Effect::draw(1)),
                },
            )
            .with_text("At the beginning of your end step, if you didn't play a land this turn, you may draw a card."),
        )
}
