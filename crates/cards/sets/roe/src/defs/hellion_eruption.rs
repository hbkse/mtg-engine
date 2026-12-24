use crate::helpers::*;
use crate::ids::HELLION_ERUPTION;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Hellion Eruption: Sacrifice all creatures you control, then create that many 4/4 red Hellion creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(HELLION_ERUPTION, "Hellion Eruption", "{5}{R}").spell(
        vec![],
        Effect::seq(vec![
            Effect::sacrifice(Objects::Matching(creatures_you_control())).named("sacrificed"),
            Effect::create_tokens_for(
                PlayerRef::Controller,
                token("roe", crate::token_ids::HELLION),
                Amount::named("sacrificed"),
            ),
        ]),
    )
}
