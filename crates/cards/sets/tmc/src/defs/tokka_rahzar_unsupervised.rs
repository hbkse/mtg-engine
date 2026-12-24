use crate::helpers::*;
use crate::ids::TOKKA_RAHZAR_UNSUPERVISED;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Tokka & Rahzar, Unsupervised: First strike
// Whenever another nontoken creature you control leaves the battlefield, put a +1/+1 counter on Tokka & Rahzar and create a Treasure token. This ability triggers only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TOKKA_RAHZAR_UNSUPERVISED,
        "Tokka & Rahzar, Unsupervised",
        "{2}{R}",
        &["Turtle", "Wolf", "Mutant"],
        3,
        3,
    )
    .legendary()
    .with_keywords(&[Keyword::FirstStrike])
    .with_ability(
        Ability::triggered(
            Trigger::leaves_battlefield(creatures_you_control().other().token(false)),
            vec![],
            Effect::seq(vec![
                Effect::plus_one_counters_on_self(1),
                Effect::create_tokens(token("tmc", token_ids::TREASURE), 1),
            ]),
        )
        .triggers_only_once_each_turn()
        .with_text("Whenever another nontoken creature you control leaves the battlefield, put a +1/+1 counter on Tokka & Rahzar and create a Treasure token. This ability triggers only once each turn."),
    )
}
