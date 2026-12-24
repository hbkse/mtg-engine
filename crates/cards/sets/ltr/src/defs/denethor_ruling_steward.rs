use crate::helpers::*;
use crate::ids::DENETHOR_RULING_STEWARD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};
use mtg_engine_core::event::EventFilter;

// Denethor, Ruling Steward: At the beginning of your end step, if a creature died under your control this turn, create a 1/1 white Human Soldier creature token.
// {2}, Sacrifice another creature: Each opponent loses 1 life and you gain 1 life.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        DENETHOR_RULING_STEWARD,
        "Denethor, Ruling Steward",
        "{1}{W}{B}",
        &["Human", "Noble"],
        2,
        4,
    )
    .legendary()
    .with_ability(
        Ability::triggered_if(
            Trigger::your_end_step(),
            // Rule 603.10a: judged as it last existed on the battlefield, so
            // "under your control".
            Condition::happened_this_turn(EventFilter::dies(creatures_you_control())),
            vec![],
            Effect::create_tokens(token("ltr", token_ids::HUMAN_SOLDIER_1_1_WHITE), 1),
        )
        .with_text("At the beginning of your end step, if a creature died under your control this turn, create a 1/1 white Human Soldier creature token."),
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{2}"),
                Cost::SacrificeMatching(creatures_you_control().other()),
            ],
            vec![],
            drain(1),
        )
        .with_text("{2}, Sacrifice another creature: Each opponent loses 1 life and you gain 1 life."),
    )
}
