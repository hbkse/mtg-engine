use crate::ids::REPERCUSSION;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Repercussion: Whenever a creature is dealt damage, this enchantment deals that much damage to that creature's controller.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(REPERCUSSION, "Repercussion", "{1}{R}{R}")
.with_ability(Ability::triggered(Trigger::dealt_damage(ObjectFilter::creature()), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)), amount: Amount::EventAmount }).with_text("Whenever a creature is dealt damage, this enchantment deals that much damage to that creature's controller."))
}
