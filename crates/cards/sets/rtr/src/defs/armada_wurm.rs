use crate::helpers::*;
use crate::ids::ARMADA_WURM;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Armada Wurm: Trample
// When this creature enters, create a 5/5 green Wurm creature token with trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        ARMADA_WURM,
        "Armada Wurm",
        "{2}{G}{G}{W}{W}",
        &["Wurm"],
        5,
        5,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("rtr", token_ids::WURM_5_5_GREEN_TRAMPLE),
            1,
        ))
        .with_text(
            "When this creature enters, create a 5/5 green Wurm creature token with trample.",
        ),
    )
}
