use crate::helpers::*;
use crate::ids::FATED_INTERVENTION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect};

// Fated Intervention: Create two 3/3 green Centaur enchantment creature tokens. If it's your turn, scry 2.
pub fn card() -> CardDefinition {
    CardDefinition::instant(FATED_INTERVENTION, "Fated Intervention", "{2}{G}{G}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("bng", token_ids::CENTAUR_3_3_GREEN_ENCHANTMENT), 2),
            Effect::when(Condition::YourTurn, Effect::scry(2)),
        ]),
    )
}
