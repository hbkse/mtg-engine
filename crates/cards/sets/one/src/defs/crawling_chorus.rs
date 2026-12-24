use crate::helpers::*;
use crate::ids::CRAWLING_CHORUS;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;

// Crawling Chorus: Toxic 1 (Players dealt combat damage by this creature also get a poison counter.)
// When this creature dies, create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and "This token can't block." (Players dealt combat damage by it also get a poison counter.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRAWLING_CHORUS,
        "Crawling Chorus",
        "{W}",
        &["Phyrexian", "Horror"],
        1,
        1,
    )
    .with_ability(Ability::toxic(1))
    .with_ability(
        Ability::when_dies(Effect::create_tokens(
            token("one", token_ids::PHYREXIAN_MITE),
            1,
        ))
        .with_text("When this creature dies, create a 1/1 colorless Phyrexian Mite artifact creature token with toxic 1 and \"This token can't block.\""),
    )
}
