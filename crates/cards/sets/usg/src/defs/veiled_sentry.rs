use crate::helpers::*;
use crate::ids::VEILED_SENTRY;
use mtg_engine_core::ability::{Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Veiled Sentry: When an opponent casts a spell, if this permanent is an enchantment, it becomes an Illusion creature with power and toughness each equal to that spell's mana value.
pub fn card() -> CardDefinition {
    let mana_value = || Amount::Quantity {
        of: Objects::Triggering,
        what: Quantity::ManaValue,
    };
    CardDefinition::enchantment(VEILED_SENTRY, "Veiled Sentry", "{U}")
.with_ability(wakes(Trigger::casts(Who::Opponent, ObjectFilter::spell()), Effect::seq(vec![becomes_creature(0, 0, &["Illusion"], vec![]), Effect::set_base_power_toughness(Objects::This, mana_value(), mana_value(), false)]), "When an opponent casts a spell, if this permanent is an enchantment, it becomes an Illusion creature with power and toughness each equal to that spell's mana value."))
}
