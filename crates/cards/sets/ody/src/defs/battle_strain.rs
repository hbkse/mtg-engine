use crate::ids::BATTLE_STRAIN;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{DamageTo, Effect, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Battle Strain: Whenever a creature blocks, this enchantment deals 1 damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(BATTLE_STRAIN, "Battle Strain", "{1}{R}")
    .with_ability(Ability::triggered(Trigger::Blocks { what: ObjectFilter::creature(), each_creature: false, blocked: None }, vec![], Effect::damage(1, DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)))).with_text("Whenever a creature blocks, this enchantment deals 1 damage to that creature's controller."))
}
