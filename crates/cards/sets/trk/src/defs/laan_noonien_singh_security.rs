use crate::helpers::*;
use crate::ids::LAAN_NOONIEN_SINGH_SECURITY;
use mtg_engine_core::ability::{Ability, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// La'An Noonien-Singh, Security: Whenever you attack while creatures you control have total power 8 or greater, target creature can't block this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LAAN_NOONIEN_SINGH_SECURITY,
        "La'An Noonien-Singh, Security",
        "{2}{R}{R}",
        &["Human", "Soldier"],
        4,
        3,
    )
    .legendary()
    .with_ability(
        Ability::triggered(
            // Rule 603.2: "while" is checked as attackers are declared.
            Trigger::While {
                trigger: Box::new(Trigger::attack(Who::You, 1)),
                condition: Condition::AmountAtLeast {
                    amount: Amount::Aggregate {
                        over: Objects::Matching(creatures_you_control()),
                        what: Aggregate::TotalPower,
                    },
                    n: 8,
                },
            },
            vec![TargetSpec::creature()],
            Effect::restrict(Objects::Target(0), Restriction::CantBlock),
        )
        .with_text("Whenever you attack while creatures you control have total power 8 or greater, target creature can't block this turn."),
    )
}
