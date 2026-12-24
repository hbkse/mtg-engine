use crate::helpers::*;
use crate::ids::HORNCALLERS_CHANT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Horncaller's Chant: Create a 4/4 green Rhino creature token with trample, then populate. (Create a token that's a copy of a creature token you control.)
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HORNCALLERS_CHANT, "Horncaller's Chant", "{7}{G}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("rtr", token_ids::RHINO), 1),
            Effect::populate(),
        ]),
    )
}
