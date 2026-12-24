use crate::helpers::*;
use crate::ids::STARPORT_SECURITY;
use mtg_engine_core::ability::{Ability, ActivatedAbility, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Starport Security: {3}{W}, {T}: Tap another target creature. This ability costs {2} less to activate if you control a creature with a +1/+1 counter on it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        STARPORT_SECURITY,
        "Starport Security",
        "{W}",
        &["Robot", "Soldier"],
        1,
        1,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::Activated(ActivatedAbility {
            costs_less: Some(Amount::IfElse {
                condition: Box::new(you_control_one(
                    ObjectFilter::creature()
                        .you_control()
                        .with_counter(CounterKind::PlusOnePlusOne),
                )),
                then: Box::new(Amount::Fixed(2)),
                otherwise: Box::new(Amount::Fixed(0)),
            }),
            ..ActivatedAbility::new(
                vec![mana("{3}{W}"), Cost::Tap],
                vec![TargetSpec::creature().other()],
                Effect::Tap(Objects::Target(0)),
            )
        })
        .with_text("{3}{W}, {T}: Tap another target creature. This ability costs {2} less to activate if you control a creature with a +1/+1 counter on it."),
    )
}
