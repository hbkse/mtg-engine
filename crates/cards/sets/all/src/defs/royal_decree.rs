use crate::ids::ROYAL_DECREE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, That};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::ObjectFilter;

// Royal Decree: Cumulative upkeep {W} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// Whenever a Swamp, Mountain, black permanent, or red permanent becomes tapped, this enchantment deals 1 damage to that permanent's controller.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(ROYAL_DECREE,"Royal Decree","{2}{W}{W}")
.with_ability(Ability::cumulative_upkeep("{W}"))
.with_ability(Ability::triggered(Trigger::becomes_tapped(ObjectFilter::permanent().any_of(vec![ObjectFilter::permanent().subtype("Swamp").subtype("Mountain"), ObjectFilter::permanent().color(Color::Black).color(Color::Red)])), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)), amount: Amount::Fixed(1) }).with_text("Whenever a Swamp, Mountain, black permanent, or red permanent becomes tapped, this enchantment deals 1 damage to that permanent's controller."))
}
