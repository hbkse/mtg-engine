use crate::ids::SCALD;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Scald: Whenever a player taps an Island for mana, this enchantment deals 1 damage to that player.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(SCALD, "Scald", "{1}{R}")
.with_ability(Ability::triggered(Trigger::TappedForMana(ObjectFilter::permanent().subtype("Island")), vec![], Effect::DealDamage { from: Objects::This, to: DamageTo::Players(PlayerRef::Triggering), amount: Amount::Fixed(1) }).with_text("Whenever a player taps an Island for mana, this enchantment deals 1 damage to that player."))
}
