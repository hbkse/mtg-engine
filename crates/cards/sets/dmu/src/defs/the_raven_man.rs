use crate::helpers::*;
use crate::ids::THE_RAVEN_MAN;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, PlayerRef};
use mtg_engine_core::event::EventFilter;
use mtg_engine_core::turn::Step;

// The Raven Man: At the beginning of each end step, if a player discarded a card this turn, create a 1/1 black Bird creature token with flying and "This token can't block."
// {3}{B}, {T}: Each opponent discards a card. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THE_RAVEN_MAN,
        "The Raven Man",
        "{1}{B}",
        &["Human", "Wizard"],
        2,
        1,
    )
    .legendary()
    .with_ability(
        // Rule 603.4: an intervening "if".
        Ability::triggered_if(
            Trigger::step_begins(Step::End, Who::Any),
            Condition::happened_this_turn(EventFilter::discarded(Who::Any)),
            vec![],
            Effect::create_tokens(token("dmu", token_ids::BIRD_1_1_BLACK), 1),
        )
        .with_text("At the beginning of each end step, if a player discarded a card this turn, create a 1/1 black Bird creature token with flying and \"This token can't block.\""),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![mana("{3}{B}"), Cost::Tap],
            vec![],
            discard_for(1, PlayerRef::EachOpponent),
        )
        .with_text("{3}{B}, {T}: Each opponent discards a card. Activate only as a sorcery."),
    )
}
