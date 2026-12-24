use crate::helpers::*;
use crate::ids::RAFT_SECURITY_OFFICER;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Raft Security Officer: {2}, {T}: Tap target creature. This ability costs {1} less to activate if it targets a creature with power 3 or less.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        RAFT_SECURITY_OFFICER,
        "Raft Security Officer",
        "{1}{W}",
        &["Human", "Soldier"],
        1,
        3,
    )
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(Amount::IfElse {
                condition: Box::new(Condition::Matches {
                    what: Objects::Target(0),
                    filter: ObjectFilter::creature().max_power(3),
                }),
                then: Box::new(Amount::Fixed(1)),
                otherwise: Box::new(Amount::Fixed(0)),
            }),
            ..ActivatedAbility::new(
                vec![mana("{2}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::Tap(Objects::Target(0)),
            )
        })
        .with_text("{2}, {T}: Tap target creature. This ability costs {1} less to activate if it targets a creature with power 3 or less."),
    )
}
