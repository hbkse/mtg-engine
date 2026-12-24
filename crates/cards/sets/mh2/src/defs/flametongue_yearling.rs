use crate::helpers::*;
use crate::ids::FLAMETONGUE_YEARLING;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, Quantity};
use mtg_engine_core::target::TargetSpec;

// Flametongue Yearling: Multikicker {2} (You may pay an additional {2} any number of times as you cast this spell.)
// This creature enters with a +1/+1 counter on it for each time it was kicked.
// When this creature enters, it deals damage equal to its power to target creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        FLAMETONGUE_YEARLING,
        "Flametongue Yearling",
        "{R}{R}",
        &["Kavu"],
        2,
        1,
    )
    .with_ability(Ability::multikicker("{2}"))
    .with_ability(enters_with_plus_one_counter_per_kick())
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::creature()],
            // Rule 608.2h: its power as it last existed if it has left.
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Quantity {
                    of: Objects::This,
                    what: Quantity::Power,
                },
            },
        )
        .with_text(
            "When this creature enters, it deals damage equal to its power to target creature.",
        ),
    )
}
