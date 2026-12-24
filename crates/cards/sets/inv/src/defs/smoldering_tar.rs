use crate::helpers::*;
use crate::ids::SMOLDERING_TAR;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Smoldering Tar: At the beginning of your upkeep, target player loses 1 life.
// Sacrifice this enchantment: It deals 4 damage to target creature. Activate only as a sorcery.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SMOLDERING_TAR, "Smoldering Tar", "{2}{B}{R}")
        .with_ability(
            Ability::triggered(
                Trigger::your_upkeep(),
                vec![TargetSpec::player()],
                lose(1, PlayerRef::Target(0)),
            )
            .with_text("At the beginning of your upkeep, target player loses 1 life."),
        )
        .with_ability(
            Ability::activated(
                vec![Cost::SacrificeThis],
                vec![TargetSpec::creature()],
                Effect::damage(4, 0),
            )
            .activate_only_as_sorcery()
            .with_text("Sacrifice this enchantment: It deals 4 damage to target creature. Activate only as a sorcery."),
        )
}
