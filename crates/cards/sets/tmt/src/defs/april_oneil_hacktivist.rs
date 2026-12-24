use crate::ids::APRIL_ONEIL_HACKTIVIST;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, Window};
use mtg_engine_core::target::ObjectFilter;

// April O'Neil, Hacktivist: At the beginning of your end step, draw a card for each card type among spells you've cast this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        APRIL_ONEIL_HACKTIVIST,
        "April O'Neil, Hacktivist",
        "{3}{U}",
        &["Human", "Scientist"],
        1,
        5,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            Effect::DrawCards {
                player: PlayerRef::Controller,
                count: Amount::CardTypesAmongEvents {
                    event: EventFilter::cast(Who::You, ObjectFilter::spell()),
                    window: Window::ThisTurn,
                },
            },
        )
        .with_text("At the beginning of your end step, draw a card for each card type among spells you've cast this turn."),
    )
}
