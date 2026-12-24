use crate::helpers::*;
use crate::ids::WORF_HONOR_BOUND_WARRIOR;
use mtg_engine_core::ability::{Ability, Cost, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Effect, Objects};

// Worf, Honor-Bound Warrior: Whenever you attack while creatures you control have total power 8 or greater, double Worf's power until end of turn.
// Tap two untapped artifacts and/or creatures you control: Put a +1/+1 counter on Worf. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        WORF_HONOR_BOUND_WARRIOR,
        "Worf, Honor-Bound Warrior",
        "{R/W}{R/W}",
        &["Klingon", "Warrior", "Officer"],
        1,
        1,
    )
    .legendary()
    .with_ability(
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
            Effect::double_power(Objects::This),
        )
        .with_text("Whenever you attack while creatures you control have total power 8 or greater, double Worf's power until end of turn."),
    )
    .with_ability(
        Ability::activated_sorcery(
            vec![Cost::tap_matching(artifact_or_creature().you_control().tapped(false), 2)],
            vec![],
            plus_one_counter(Objects::This),
        )
        .with_text("Tap two untapped artifacts and/or creatures you control: Put a +1/+1 counter on Worf. Activate only as a sorcery."),
    )
}
