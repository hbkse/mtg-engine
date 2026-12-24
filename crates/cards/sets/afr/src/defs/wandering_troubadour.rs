use crate::ids::WANDERING_TROUBADOUR;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// Wandering Troubadour: At the beginning of your end step, if you had a land enter the battlefield under your control this turn, venture into the dungeon. (Enter the first room or advance to the next room.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WANDERING_TROUBADOUR,
        "Wandering Troubadour",
        "{3}{G}",
        &["Dragon", "Bard"],
        4,
        2,
    )
    // Rules 603.4 / 701.49.
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            Condition::Happened {
                // Rule 110.2: under your control as it entered.
                event: EventFilter::enters(ObjectFilter::permanent().with_type(CardType::Land))
                    .by(Who::You),
                window: Window::ThisTurn,
            },
            vec![],
            Effect::venture(),
        )
        .with_text("At the beginning of your end step, if you had a land enter the battlefield under your control this turn, venture into the dungeon."),
    )
}
