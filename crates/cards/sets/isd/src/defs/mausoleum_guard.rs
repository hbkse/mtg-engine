use crate::helpers::*;
use crate::ids::MAUSOLEUM_GUARD;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Mausoleum Guard: When this creature dies, create two 1/1 white Spirit creature tokens with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAUSOLEUM_GUARD,
        "Mausoleum Guard",
        "{3}{W}",
        &["Human", "Scout"],
        2,
        2,
    )
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("isd", token_ids::SPIRIT_1_1_WHITE_FLYING),
            2,
        ))
        .with_text(
            "When this creature dies, create two 1/1 white Spirit creature tokens with flying.",
        ),
    )
}
