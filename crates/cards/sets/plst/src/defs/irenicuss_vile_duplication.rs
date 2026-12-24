use crate::helpers::*;
use crate::ids::IRENICUSS_VILE_DUPLICATION;
use mtg_engine_core::ability::{Ability, CopyExceptions, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Irenicus's Vile Duplication: Create a token that's a copy of target creature you control, except the token has flying and it isn't legendary.
pub fn card() -> CardDefinition {
    CardDefinition::sorcery(
        IRENICUSS_VILE_DUPLICATION,
        "Irenicus's Vile Duplication",
        "{3}{U}",
    )
    .spell(
        vec![TargetSpec::creature().you_control()],
        // Rule 707.9: the exceptions are part of the copy.
        token_copy(
            Objects::Target(0),
            CopyExceptions {
                add_abilities: vec![Ability::Keyword(Keyword::Flying)],
                not_legendary: true,
                ..Default::default()
            },
        ),
    )
}
