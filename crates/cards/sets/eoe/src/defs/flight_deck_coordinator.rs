use crate::helpers::*;
use crate::ids::FLIGHT_DECK_COORDINATOR;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Flight-Deck Coordinator: At the beginning of your end step, if you control two or more tapped creatures, you gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLIGHT_DECK_COORDINATOR,
        "Flight-Deck Coordinator",
        "{2}{W}",
        &["Human", "Soldier"],
        3,
        3,
    )
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            control_at_least(ObjectFilter::creature().tapped(true), 2),
            vec![],
            Effect::gain_life(2),
        )
        .with_text("At the beginning of your end step, if you control two or more tapped creatures, you gain 2 life."),
    )
}
