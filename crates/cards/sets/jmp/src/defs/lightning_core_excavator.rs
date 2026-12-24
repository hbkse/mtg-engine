use crate::helpers::*;
use crate::ids::LIGHTNING_CORE_EXCAVATOR;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Lightning-Core Excavator: {5}, {T}, Sacrifice this creature: It deals 3 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        LIGHTNING_CORE_EXCAVATOR,
        "Lightning-Core Excavator",
        "{1}",
        &["Golem"],
        0,
        3,
    )
    .also_type(CardType::Artifact)
    .with_ability(
        Ability::activated(
            vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis],
            vec![TargetSpec::any_target()],
            Effect::damage(3, 0),
        )
        .with_text("{5}, {T}, Sacrifice this creature: It deals 3 damage to any target."),
    )
}
