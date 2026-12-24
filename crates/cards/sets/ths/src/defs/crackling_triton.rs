use crate::helpers::*;
use crate::ids::CRACKLING_TRITON;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Crackling Triton: {2}{R}, Sacrifice this creature: It deals 2 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        CRACKLING_TRITON,
        "Crackling Triton",
        "{2}{U}",
        &["Merfolk", "Wizard"],
        2,
        3,
    )
    .with_ability(
        Ability::activated(
            vec![mana("{2}{R}"), Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(2, 0),
        )
        .with_text("{2}{R}, Sacrifice this creature: It deals 2 damage to any target."),
    )
}
