use crate::helpers::*;
use crate::ids::FARAMIR_PRINCE_OF_ITHILIEN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::{EventFilter, EventPredicate};
use mtg_engine_core::state::DelayedAt;

// Faramir, Prince of Ithilien: At the beginning of your end step, choose an opponent. At the beginning of that player's next end step, you draw a card if they didn't attack you that turn. Otherwise, create three 1/1 white Human Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FARAMIR_PRINCE_OF_ITHILIEN,
        "Faramir, Prince of Ithilien",
        "{2}{W}{U}",
        &["Human", "Noble"],
        3,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            Trigger::your_end_step(),
            vec![],
            // Rule 603.7a: a delayed triggered ability.
            Effect::delayed(
                DelayedAt::NextEndStepOf(PlayerRef::EachOpponent),
                Effect::if_else(
                    // Not a planeswalker you control or a battle.
                    Condition::happened_this_turn(
                        EventFilter::attacked(Who::Opponent)
                            .with(EventPredicate::ObjectAttackedPlayer(PlayerRef::Controller)),
                    ),
                    Effect::create_tokens(token("ltr", token_ids::HUMAN_SOLDIER_1_1_WHITE), 3),
                    Effect::draw(1),
                ),
            ),
        )
        .with_text("At the beginning of your end step, choose an opponent. At the beginning of that player's next end step, you draw a card if they didn't attack you that turn. Otherwise, create three 1/1 white Human Soldier creature tokens."),
    )
}
