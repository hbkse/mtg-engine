use crate::ids::WARY_FARMER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::target::ObjectFilter;

// Wary Farmer: At the beginning of your end step, if another creature entered the battlefield under your control this turn, surveil 1. (Look at the top card of your library. You may put it into your graveyard.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WARY_FARMER,
        "Wary Farmer",
        "{1}{G/W}{G/W}",
        &["Kithkin", "Citizen"],
        3,
        3,
    )
    .with_ability(
        // Rule 603.4: an intervening "if" clause.
        Ability::triggered_if(
            Trigger::your_end_step(),
            // Rule 110.2: under your control as it entered.
            Condition::happened_this_turn(
                EventFilter::enters(ObjectFilter::creature().other()).by(Who::You),
            ),
            vec![],
            Effect::surveil(1),
        )
        .with_text("At the beginning of your end step, if another creature entered the battlefield under your control this turn, surveil 1."),
    )
}
