use crate::helpers::*;
use crate::ids::SOMBERWALD_ALPHA;
use mtg_engine_core::ability::{Ability, Keyword::Trample, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Somberwald Alpha: Whenever a creature you control becomes blocked, it gets +1/+1 until end of turn.
// {1}{G}: Target creature you control gains trample until end of turn. (It can deal excess combat damage to the player or planeswalker it's attacking.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SOMBERWALD_ALPHA,
        "Somberwald Alpha",
        "{3}{G}",
        &["Wolf"],
        3,
        2,
    )
    .with_ability(
        // Rule 509.3c.
        Ability::triggered(
            Trigger::BecomesBlocked {
                what: creatures_you_control(),
                each_creature: false,
                by: None,
            },
            vec![],
            Effect::pump(Objects::Triggering, 1, 1),
        )
        .with_text(
            "Whenever a creature you control becomes blocked, it gets +1/+1 until end of turn.",
        ),
    )
    .with_ability(
        Ability::activated(
            vec![mana("{1}{G}")],
            vec![TargetSpec::creature().you_control()],
            Effect::gain_keyword(Objects::Target(0), Trample),
        )
        .with_text("{1}{G}: Target creature you control gains trample until end of turn."),
    )
}
