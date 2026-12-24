use crate::helpers::*;
use crate::ids::RAT_OUT;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Rat Out: Up to one target creature gets -1/-1 until end of turn. You create a 1/1 black Rat creature token with "This token can't block."
pub fn card() -> CardDefinition {
    CardDefinition::instant(RAT_OUT, "Rat Out", "{B}").spell(
        vec![TargetSpec::creature().optional()],
        Effect::seq(vec![
            Effect::pump(0, -1, -1),
            Effect::create_tokens(
                token("woe", token_ids::RAT_1_1_BLACK_THIS_TOKEN_CANT_BLOCK),
                1,
            ),
        ]),
    )
}
