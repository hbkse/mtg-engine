use crate::helpers::*;
use crate::ids::MISHRAS_ONSLAUGHT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mishra's Onslaught: Choose one —
// • Create two 1/1 colorless Soldier artifact creature tokens.
// • Creatures you control get +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::instant(MISHRAS_ONSLAUGHT, "Mishra's Onslaught", "{3}{R}").modal(vec![
        (
            vec![],
            Effect::create_tokens(token("bro", token_ids::SOLDIER_1_1_COLORLESS), 2),
        ),
        (vec![], pump_team(2, 0)),
    ])
}
