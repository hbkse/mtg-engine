use crate::helpers::*;
use crate::ids::CARRION_CALL;
use crate::token_ids;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Carrion Call: Create two 1/1 green Phyrexian Insect creature tokens with infect. (They deal damage to creatures in the form of -1/-1 counters and to players in the form of poison counters.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(CARRION_CALL, "Carrion Call", "{3}{G}").spell(
        vec![],
        Effect::create_tokens(token("som", token_ids::INSECT_1_1_GREEN_INFECT), 2),
    )
}
