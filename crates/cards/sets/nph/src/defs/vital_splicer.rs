use crate::helpers::*;
use crate::ids::VITAL_SPLICER;
use crate::token_ids;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Vital Splicer: When this creature enters, create a 3/3 colorless Phyrexian Golem artifact creature token.
// {1}: Regenerate target Golem you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        VITAL_SPLICER,
        "Vital Splicer",
        "{3}{G}",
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
    .with_ability(
        // "Golem" without "creature": any Golem permanent (rule 109.2).
        Ability::activated(
            vec![mana("{1}")],
            vec![TargetSpec::object(
                ObjectFilter::permanent().subtype("Golem").you_control(),
            )],
            Effect::regenerate(Objects::Target(0)),
        )
        .with_text("{1}: Regenerate target Golem you control."),
    )
}
