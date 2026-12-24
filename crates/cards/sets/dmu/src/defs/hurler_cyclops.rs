use crate::helpers::*;
use crate::ids::HURLER_CYCLOPS;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Hurler Cyclops: {1}, Sacrifice another creature: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        HURLER_CYCLOPS,
        "Hurler Cyclops",
        "{3}{R}{R}",
        &["Cyclops"],
        5,
        4,
    )
    .with_ability(
        Ability::activated(
            vec![
                mana("{1}"),
                Cost::SacrificeMatching(ObjectFilter::creature().other()),
            ],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{1}, Sacrifice another creature: This creature deals 1 damage to any target."),
    )
}
