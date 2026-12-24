use crate::helpers::*;
use crate::ids::EYES_IN_THE_SKIES;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Eyes in the Skies: Create a 1/1 white Bird creature token with flying, then populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::instant(EYES_IN_THE_SKIES, "Eyes in the Skies", "{3}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("rtr", token_ids::BIRD_1_1_WHITE), 1),
            Effect::populate(),
        ]),
    )
}
