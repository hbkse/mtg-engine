use crate::helpers::*;
use crate::ids::SENSOR_SPLICER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::ObjectFilter;

// Sensor Splicer: When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
// Golem creatures you control have vigilance.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SENSOR_SPLICER,
        "Sensor Splicer",
        "{4}{W}",
        &["Phyrexian", "Artificer"],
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
        Keyword::Vigilance,
    ))
}
