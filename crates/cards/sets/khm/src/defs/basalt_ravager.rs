use crate::helpers::*;
use crate::ids::BASALT_RAVAGER;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Aggregate, Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Basalt Ravager: When this creature enters, it deals X damage to any target, where X is the greatest number of creatures you control that have a creature type in common.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        BASALT_RAVAGER,
        "Basalt Ravager",
        "{3}{R}",
        &["Giant", "Wizard"],
        4,
        2,
    )
    .with_ability(
        Ability::triggered(
            mtg_engine_core::ability::Trigger::this_enters(),
            vec![TargetSpec::any_target()],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: Amount::Aggregate {
                    over: Objects::Matching(creatures_you_control()),
                    what: Aggregate::GreatestNumberSharingACreatureType,
                },
            },
        )
        .with_text("When this creature enters, it deals X damage to any target, where X is the greatest number of creatures you control that have a creature type in common."),
    )
}
