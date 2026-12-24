use crate::helpers::*;
use crate::ids::YOURE_CONFRONTED_BY_ROBBERS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// You're Confronted by Robbers: Choose one —
// • Stall for Time — Tap up to three target creatures.
// • Call for Aid — Create three 1/1 white Soldier creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        YOURE_CONFRONTED_BY_ROBBERS,
        "You're Confronted by Robbers",
        "{3}{W}",
    )
    .modal(vec![
        (
            vec![TargetSpec::creature().up_to(Amount::Fixed(3))],
            Effect::Tap(Objects::EachTarget),
        ),
        (
            vec![],
            Effect::create_tokens(token("clb", token_ids::SOLDIER_1_1_WHITE), 3),
        ),
    ])
}
