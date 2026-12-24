use crate::helpers::*;
use crate::ids::SLAG_STRIDER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::target::TargetSpec;

// Slag Strider: Affinity for artifacts (This spell costs {1} less to cast for each artifact you control.)
// {1}, Sacrifice an artifact: This creature deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        SLAG_STRIDER,
        "Slag Strider",
        "{5}{R}{R}",
        &["Elemental"],
        3,
        3,
    )
    .with_ability(Ability::Affinity(artifact()))
    .with_ability(
        Ability::activated(
            vec![mana("{1}"), Cost::SacrificeMatching(artifact())],
            vec![TargetSpec::any_target()],
            Effect::damage(1, 0),
        )
        .with_text("{1}, Sacrifice an artifact: This creature deals 1 damage to any target."),
    )
}
