use crate::helpers::*;
use crate::ids::EXPLOSIVE_PRODIGY;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Explosive Prodigy: Vivid — When this creature enters, it deals X damage to target creature an opponent controls, where X is the number of colors among permanents you control.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        EXPLOSIVE_PRODIGY,
        "Explosive Prodigy",
        "{1}{R}",
        &["Elemental", "Sorcerer"],
        1,
        1,
    )
    .with_ability(
        Ability::triggered(
            Trigger::this_enters(),
            vec![TargetSpec::object(opponents_creature())],
            Effect::DealDamage {
                from: Objects::This,
                to: DamageTo::Target(0),
                amount: vivid(),
            },
        )
        .with_text("Vivid — When this creature enters, it deals X damage to target creature an opponent controls, where X is the number of colors among permanents you control."),
    )
}
