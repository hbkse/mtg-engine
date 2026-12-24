use crate::helpers::*;
use crate::ids::BLADE_SPLICER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Blade Splicer: When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
// Golems you control have first strike.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BLADE_SPLICER,
        "Blade Splicer",
        "{2}{W}",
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
    // "Golems" without "creature": any Golem permanent (rule 109.2).
    .with_ability(Ability::grant(
        ObjectFilter::permanent().subtype("Golem").you_control(),
        Keyword::FirstStrike,
    ))
}
