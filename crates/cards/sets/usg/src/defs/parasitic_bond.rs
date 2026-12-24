use crate::ids::PARASITIC_BOND;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::turn::Step;

// Parasitic Bond: Enchant creature
// At the beginning of the upkeep of enchanted creature's controller, this Aura deals 2 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::aura(PARASITIC_BOND, "Parasitic Bond", "{3}{B}", ObjectFilter::creature())
.with_ability(Ability::triggered(Trigger::step_begins_of(Step::Upkeep, PlayerRef::ControllerOfAttached), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::Fixed(2) }).with_text("At the beginning of the upkeep of enchanted creature's controller, this Aura deals 2 damage to that player."))
}
