use crate::helpers::*;
use crate::ids::HOLOGRAM_JANEWAY;
use mtg_engine_core::ability::{Ability, Trigger, Who};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Aggregate, Amount, Condition, Objects};
use mtg_engine_core::target::TargetSpec;

// Hologram Janeway: Whenever you attack while creatures you control have total power 8 or greater, put a +1/+1 counter on target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HOLOGRAM_JANEWAY,
        "Hologram Janeway",
        "{2}{W}",
        &["Illusion", "Officer"],
        3,
        3,
    )
    .legendary()
    .also_type(CardType::Artifact)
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
            plus_counter(0),
        )
        .with_text("Whenever you attack while creatures you control have total power 8 or greater, put a +1/+1 counter on target creature."),
    )
}
