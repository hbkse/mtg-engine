use crate::ids::BRAMBLEGUARD_CAPTAIN;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;
use mtg_engine_core::turn::Step;

// Brambleguard Captain: At the beginning of combat on your turn, target creature you control gets +X/+0 until end of turn, where X is this creature's power.
pub fn card() -> CardDefinition {
    let power = || {
        Amount::at_least_zero(Amount::Quantity {
            of: Objects::This,
            what: Quantity::Power,
        })
    };
    CardDefinition::creature(
        BRAMBLEGUARD_CAPTAIN,
        "Brambleguard Captain",
        "{3}{R}",
        &["Mouse", "Soldier"],
        2,
        3,
    )
    .with_ability(
        Ability::triggered(
            Trigger::step_begins(Step::BeginningOfCombat, Who::You),
            vec![TargetSpec::creature().you_control()],
            Effect::Pump {
                what: Objects::Target(0),
                // Rule 107.1b: a negative power gives +0, not -N.
                power: Amount::IfElse {
                    condition: Box::new(Condition::AmountAtLeast {
                        amount: power(),
                        n: 0,
                    }),
                    then: Box::new(power()),
                    otherwise: Box::new(Amount::Fixed(0)),
                },
                toughness: Amount::Fixed(0),
            },
        )
        .with_text("At the beginning of combat on your turn, target creature you control gets +X/+0 until end of turn, where X is this creature's power."),
    )
}
