use crate::helpers::*;
use crate::ids::GELATINOUS_GENESIS;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;

// Gelatinous Genesis: Create X X/X green Ooze creature tokens.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(GELATINOUS_GENESIS, "Gelatinous Genesis", "{X}{X}{G}").spell(
        vec![],
        Effect::sized_tokens(
            token("roe", crate::token_ids::OOZE_X_X_GREEN),
            Amount::X,
            Amount::X,
        ),
    )
}
