use crate::helpers::*;
use crate::ids::GOBLIN_CADETS;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef};
use mtg_engine_core::target::TargetSpec;

// Goblin Cadets: Whenever this creature blocks or becomes blocked, target opponent gains control of it. (This removes this creature from combat.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(GOBLIN_CADETS, "Goblin Cadets", "{R}", &["Goblin"], 2, 1)
.with_ability(Ability::triggered(blocks_or_becomes_blocked(), vec![TargetSpec::opponent()], Effect::GainControl { what: Objects::This, player: PlayerRef::Target(0), until_end_of_turn: false }).with_text("Whenever this creature blocks or becomes blocked, target opponent gains control of it."))
}
