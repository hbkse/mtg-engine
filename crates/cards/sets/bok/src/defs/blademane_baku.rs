use crate::helpers::*;
use crate::ids::BLADEMANE_BAKU;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Amount;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;

// Blademane Baku: Whenever you cast a Spirit or Arcane spell, you may put a ki counter on this creature.
// {1}, Remove X ki counters from this creature: For each counter removed, this creature gets +2/+0 until end of turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(BLADEMANE_BAKU, "Blademane Baku", "{1}{R}", &["Spirit"], 1, 1)
.with_ability(ki_counter())
.with_ability(Ability::activated(vec![mana("{1}"), Cost::RemoveXCounters(named("ki"))], vec![], Effect::Pump { what: Objects::This, power: Amount::Scaled(Box::new(Amount::X), 2), toughness: Amount::Fixed(0) }).with_text("{1}, Remove X ki counters from this creature: For each counter removed, this creature gets +2/+0 until end of turn."))
}
