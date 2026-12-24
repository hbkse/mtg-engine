use crate::helpers::*;
use crate::ids::BASILICA_SHEPHERD;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Basilica Shepherd: Flying
// When this creature enters, create two 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and "This token can't block." (Players dealt combat damage by them also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASILICA_SHEPHERD,
        "Basilica Shepherd",
        "{3}{W}{W}",
        &["Phyrexian", "Angel"],
        3,
        3,
    )
    .with_keywords(&[Keyword::Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("one", token_ids::PHYREXIAN_MITE),
            2,
        ))
        .with_text("When this creature enters, create two 1/1 colorless Phyrexian Mite artifact creature tokens with toxic 1 and \"This token can't block.\""),
    )
}
