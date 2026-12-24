use crate::helpers::*;
use crate::ids::CELESTIAL_ENFORCER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Celestial Enforcer: {1}{W}, {T}: Tap target creature. Activate only if you control a creature with flying.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CELESTIAL_ENFORCER,
        "Celestial Enforcer",
        "{2}{W}",
        &["Human", "Cleric"],
        2,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            // Rule 602.5b: a restriction on when it may be activated.
            condition: Some(control_at_least(
                ObjectFilter::creature().with_keyword(Keyword::Flying),
                1,
            )),
            ..ActivatedAbility::new(
                vec![mana("{1}{W}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
        })
        .with_text("{1}{W}, {T}: Tap target creature. Activate only if you control a creature with flying."),
    )
}
