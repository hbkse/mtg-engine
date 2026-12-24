use crate::helpers::*;
use crate::ids::PENUMBRA_WURM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Penumbra Wurm: Trample
// When this creature dies, create a 6/6 black Wurm creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(PENUMBRA_WURM, "Penumbra Wurm", "{5}{G}{G}", &["Wurm"], 6, 6)
        .with_keywords(&[Keyword::Trample])
        .with_ability(
            Ability::when_dies(Effect::create_tokens(
                token("apc", token_ids::WURM_6_6_BLACK),
                1,
            ))
            .with_text(
                "When this creature dies, create a 6/6 black Wurm creature token with trample.",
            ),
        )
}
