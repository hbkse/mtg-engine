use crate::helpers::*;
use crate::ids::THOPTER_ENGINEER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, Predicate};

// Thopter Engineer: When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying.
// Artifact creatures you control have haste. (They can attack and {T} as soon as they come under your control.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        THOPTER_ENGINEER,
        "Thopter Engineer",
        "{2}{R}",
        &["Human", "Artificer"],
        1,
        3,
    )
    .with_ability(
        Ability::when_enters(Effect::create_tokens(token("m19", token_ids::THOPTER_1_1_COLORLESS), 1))
            .with_text("When this creature enters, create a 1/1 colorless Thopter artifact creature token with flying."),
    )
    .with_ability(Ability::grant(
        ObjectFilter::creature()
            .with(Predicate::Type(vec![CardType::Artifact]))
            .you_control(),
        Keyword::Haste,
    ))
}
