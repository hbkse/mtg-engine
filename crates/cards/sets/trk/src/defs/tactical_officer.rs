use crate::helpers::*;
use crate::ids::TACTICAL_OFFICER;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};

// Tactical Officer: Whenever you attack while creatures you control have total power 8 or greater, put a +1/+1 counter on this creature. Untap it.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        TACTICAL_OFFICER,
        "Tactical Officer",
        "{1}{W}",
        &["Human", "Officer"],
        2,
        1,
    )
    .with_ability(
        // Rule 603.2: the total power is checked as attackers are declared.
        Ability::triggered(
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
            vec![],
            Effect::seq(vec![
                plus_one_counter(Objects::This),
                Effect::Untap(Objects::This),
            ]),
        )
        .with_text("Whenever you attack while creatures you control have total power 8 or greater, put a +1/+1 counter on this creature. Untap it."),
    )
}
