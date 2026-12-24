use crate::helpers::*;
use crate::ids::MAUL_SPLICER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Maul Splicer: When this creature enters, create two 3/3 colorless Phyrexian Golem artifact creature tokens.
// Golem creatures you control have trample.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MAUL_SPLICER,
        "Maul Splicer",
        "{6}{G}",
        &["Phyrexian", "Human", "Artificer"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("nph", token_ids::PHYREXIAN_GOLEM),
            2,
        ))
        .with_text("When this creature enters, create two 3/3 colorless Phyrexian Golem artifact creature tokens."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Golem").you_control(),
        Keyword::Trample,
    ))
}
