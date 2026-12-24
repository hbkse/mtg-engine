use crate::helpers::*;
use crate::ids::SPECTRAL_PROCESSION;
use crate::token_ids;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Spectral Procession: Create three 1/1 white Spirit creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        SPECTRAL_PROCESSION,
        "Spectral Procession",
        "{2/W}{2/W}{2/W}",
    )
    .spell(
        vec![],
        Effect::create_tokens(token("shm", token_ids::SPIRIT_1_1_WHITE_FLYING), 3),
    )
}
