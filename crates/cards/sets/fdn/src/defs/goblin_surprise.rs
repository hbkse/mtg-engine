use crate::helpers::*;
use crate::ids::GOBLIN_SURPRISE;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects};

// Goblin Surprise: Choose one — Creatures you control get +2/+0 until end of turn; or create two 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(GOBLIN_SURPRISE, "Goblin Surprise", "{2}{R}").modal(vec![
        (
            vec![],
            Effect::Pump {
                what: Objects::Matching(creatures_you_control()),
                power: Amount::Fixed(2),
                toughness: Amount::Fixed(0),
            },
        ),
        (
            vec![],
            Effect::create_tokens(token("fdn", token_ids::GOBLIN_1_1_RED), 2),
        ),
    ])
}
