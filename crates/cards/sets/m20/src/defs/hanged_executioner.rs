use crate::helpers::*;
use crate::ids::HANGED_EXECUTIONER;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Keyword::Flying};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Hanged Executioner: Flying
// When this creature enters, create a 1/1 white Spirit creature token with flying.
// {3}{W}, Exile this creature: Exile target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HANGED_EXECUTIONER,
        "Hanged Executioner",
        "{2}{W}",
        &["Spirit"],
        1,
        1,
    )
    .with_keywords(&[Flying])
    .with_ability(
        Ability::when_enters(Effect::create_tokens(
            token("m20", token_ids::SPIRIT_1_1_WHITE_FLYING),
            1,
        ))
        .with_text(
            "When this creature enters, create a 1/1 white Spirit creature token with flying.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{3}{W}"), Cost::ExileThis],
            vec![TargetSpec::creature()],
            Effect::Exile {
                what: Objects::Target(0),
                until_source_leaves: false,
            },
        )
        .with_text("{3}{W}, Exile this creature: Exile target creature."),
    )
}
