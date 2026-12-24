use crate::helpers::*;
use crate::ids::SHIPWRECK_PATROL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::TargetSpec;

// Shipwreck Patrol: When this creature enters, tap target creature an opponent controls and put a stun counter on it. (If a permanent with a stun counter would become untapped, remove one from it instead.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(SHIPWRECK_PATROL, "Shipwreck Patrol", "{3}{U}", &["Merfolk", "Warrior"], 3, 3)
.with_ability(Ability::triggered(Trigger::this_enters(), vec![TargetSpec::creature().opponent_controls()], tap_and_stun(Objects::Target(0))).with_text("When this creature enters, tap target creature an opponent controls and put a stun counter on it."))
}
