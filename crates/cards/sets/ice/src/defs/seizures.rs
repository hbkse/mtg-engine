use crate::helpers::ice_age::unless_pays;
use crate::ids::SEIZURES;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::target::ObjectFilter;

// Seizures: Enchant creature
// Whenever enchanted creature becomes tapped, this Aura deals 3 damage to that creature's controller unless that player pays {3}.
pub fn card() -> CardDefinition {
    CardDefinition::aura(SEIZURES,"Seizures","{1}{B}",ObjectFilter::creature())
.with_ability(Ability::triggered(Trigger::becomes_tapped(ObjectFilter::attached()), vec![], unless_pays(PlayerRef::ControllerOf(That::Triggering), "{3}", Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)), amount: Amount::Fixed(3) })).with_text("Whenever enchanted creature becomes tapped, this Aura deals 3 damage to that creature's controller unless that player pays {3}."))
}
