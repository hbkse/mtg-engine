use crate::helpers::*;
use crate::ids::DWARVEN_SCORCHER;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Dwarven Scorcher: Sacrifice this creature: This creature deals 1 damage to target creature unless that creature's controller has this creature deal 2 damage to them.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DWARVEN_SCORCHER, "Dwarven Scorcher", "{R}", &["Dwarf"], 1, 1)
    .with_ability(Ability::activated(vec![Cost::SacrificeThis], vec![TargetSpec::creature()], unless_damaged(PlayerRef::ControllerOfTarget(0), 2, Effect::damage(1, 0))).with_text("Sacrifice this creature: This creature deals 1 damage to target creature unless that creature's controller has this creature deal 2 damage to them."))
}
