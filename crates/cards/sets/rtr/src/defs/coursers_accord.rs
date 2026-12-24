use crate::helpers::*;
use crate::ids::COURSERS_ACCORD;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Coursers' Accord: Create a 3/3 green Centaur creature token, then populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(COURSERS_ACCORD, "Coursers' Accord", "{4}{G}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("rtr", token_ids::CENTAUR_3_3_GREEN), 1),
            Effect::populate(),
        ]),
    )
}
