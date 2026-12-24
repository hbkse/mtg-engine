use crate::helpers::*;
use crate::ids::SPECTRAL_RESERVES;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spectral Reserves: Create two 1/1 white Spirit creature tokens with flying. You gain 2 life.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(SPECTRAL_RESERVES, "Spectral Reserves", "{3}{W}").spell(
        vec![],
        Effect::seq(vec![
            Effect::create_tokens(token("emn", token_ids::SPIRIT_1_1_WHITE_FLYING), 2),
            Effect::gain_life(2),
        ]),
    )
}
