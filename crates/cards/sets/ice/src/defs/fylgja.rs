use crate::helpers::*;
use crate::ids::FYLGJA;
use mtg_engine_core::ability::{Ability, Cost, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects};
use mtg_engine_core::target::ObjectFilter;

// Fylgja: Enchant creature
// This Aura enters with four healing counters on it.
// Remove a healing counter from this Aura: Prevent the next 1 damage that would be dealt to enchanted creature this turn.
// {2}{W}: Put a healing counter on this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(FYLGJA,"Fylgja","{W}",ObjectFilter::creature())
.with_ability(Ability::Static(StaticAbility::EntersWithCounters { filter: ObjectFilter::attached_self(), counter: named("healing"), count: Amount::Fixed(4), condition: None }))
.with_ability(
// Rule 615.7: the shield stays on the creature it's put on.
Ability::activated(vec![Cost::RemoveCounters { counter: named("healing"), count: 1 }], vec![], Effect::prevent_next_damage_to_target(DamageTo::Each(ObjectFilter::attached()), Amount::Fixed(1))).with_text("Remove a healing counter from this Aura: Prevent the next 1 damage that would be dealt to enchanted creature this turn."))
.with_ability(Ability::activated(vec![mana("{2}{W}")], vec![], put_counters(Objects::This, named("healing"), 1)).with_text("{2}{W}: Put a healing counter on this Aura."))
}
