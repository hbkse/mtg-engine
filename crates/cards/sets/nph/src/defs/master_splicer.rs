use crate::helpers::*;
use crate::ids::MASTER_SPLICER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Master Splicer: When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
// Golems you control get +1/+1.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        MASTER_SPLICER,
        "Master Splicer",
        "{3}{W}",
        &["Phyrexian", "Human", "Artificer"],
        1,
        1,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("m20", token_ids::PHYREXIAN_GOLEM),
            1,
        ))
        .with_text("When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token."),
    )
    .with_ability(Ability::anthem(
        ObjectFilter::permanent().subtype("Golem").you_control(),
        1,
        1,
    ))
}
