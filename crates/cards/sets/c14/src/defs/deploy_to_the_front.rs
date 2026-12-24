use crate::helpers::*;
use crate::ids::DEPLOY_TO_THE_FRONT;
use crate::token_ids;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Deploy to the Front: Create X 1/1 white Soldier creature tokens, where X is the number of creatures on the battlefield.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(DEPLOY_TO_THE_FRONT, "Deploy to the Front", "{5}{W}{W}").spell(
        vec![],
        Effect::create_tokens_for(
            PlayerRef::Controller,
            token("c14", token_ids::SOLDIER_1_1_WHITE),
            count(ObjectFilter::creature()),
        ),
    )
}
