use crate::helpers::*;
use crate::ids::WING_SPLICER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Wing Splicer: When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
// Golem creatures you control have flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WING_SPLICER,
        "Wing Splicer",
        "{3}{U}",
        &["Phyrexian", "Human", "Artificer"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("nph", token_ids::PHYREXIAN_GOLEM),
            1,
        ))
        .with_text("When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature().subtype("Golem").you_control(),
        Keyword::Flying,
    ))
}
