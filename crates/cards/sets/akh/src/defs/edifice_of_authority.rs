use crate::helpers::*;
use crate::ids::EDIFICE_OF_AUTHORITY;
use mtg_engine_core::ability::Restriction;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::effect::{Amount, Effect, Objects};
use mtg_engine_core::target::*;

// Edifice of Authority: {1}, {T}: Target creature can't attack this turn. Put a brick counter on this artifact.
// {1}, {T}: Until your next turn, target creature can't attack or block and its activated abilities can't be activated. Activate only if there are three or more brick counters on this artifact.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(EDIFICE_OF_AUTHORITY, "Edifice of Authority", "{3}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::Tap],
                vec![TargetSpec::creature()],
                Effect::seq(vec![
                    Effect::restrict(Objects::Target(0), Restriction::CantAttack),
                    put_counters(Objects::This, named("brick"), 1),
                ]),
            )
            .with_text("{1}, {T}: Target creature can't attack this turn. Put a brick counter on this artifact."),
        )
        .with_ability(
            Ability::Activated(ActivatedAbility {
                condition: Some(Condition::AmountAtLeast {
                    amount: Amount::Quantity {
                        of: Objects::This,
                        what: Quantity::Counters(named("brick")),
                    },
                    n: 3,
                }),
                ..ActivatedAbility::new(
                    vec![mana("{1}"), Cost::Tap],
                    vec![TargetSpec::creature()],
                    Effect::UntilYourNextTurn(Box::new(Effect::seq(vec![
                        Effect::restrict(Objects::Target(0), Restriction::CantAttackOrBlock),
                        Effect::restrict(
                            Objects::Target(0),
                            Restriction::abilities_cant_be_activated(),
                        ),
                    ]))),
                )
            })
            .with_text("{1}, {T}: Until your next turn, target creature can't attack or block and its activated abilities can't be activated. Activate only if there are three or more brick counters on this artifact."),
        )
}
