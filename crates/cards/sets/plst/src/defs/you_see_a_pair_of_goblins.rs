use crate::helpers::{creatures_you_control, pump_all, token};
use crate::ids::YOU_SEE_A_PAIR_OF_GOBLINS;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect};

// You See a Pair of Goblins: Choose one —
// • Charge Them — Creatures you control get +2/+0 until end of turn.
// • Befriend Them — Create two 1/1 red Goblin creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::instant(
        YOU_SEE_A_PAIR_OF_GOBLINS,
        "You See a Pair of Goblins",
        "{2}{R}",
    )
    .modal(vec![
        (vec![], pump_all(creatures_you_control(), Amount::Fixed(2))),
        (
            vec![],
            Effect::create_tokens(token("afr", token_ids::GOBLIN_1_1_RED), 2),
        ),
    ])
}
