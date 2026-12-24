use crate::helpers::*;
use crate::ids::MAKESHIFT_MUNITIONS;
use mtg_engine_core::ability::*;
use mtg_engine_core::card::*;
use mtg_engine_core::effect::*;
use mtg_engine_core::target::*;

// Makeshift Munitions: {1}, Sacrifice an artifact or creature: This enchantment deals 1 damage to any target.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(MAKESHIFT_MUNITIONS, "Makeshift Munitions", "{1}{R}")
        .with_ability(
            Ability::activated(
                vec![mana("{1}"), Cost::SacrificeMatching(artifact_or_creature())],
                vec![TargetSpec::any_target()],
                Effect::damage(1, 0),
            )
            .with_text("{1}, Sacrifice an artifact or creature: This enchantment deals 1 damage to any target."),
        )
}
