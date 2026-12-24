use crate::helpers::ice_age::{draw_next_upkeep, tap_enchanted};
use crate::helpers::*;
use crate::ids::KROVIKAN_PLAGUE;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::object::CounterKind;
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Krovikan Plague: Enchant non-Wall creature you control
// When this Aura enters, draw a card at the beginning of the next turn's upkeep.
// Tap enchanted creature: This Aura deals 1 damage to any target. Put a -0/-1 counter on enchanted creature. Activate only if enchanted creature is untapped.
pub fn card() -> CardDefinition {
    CardDefinition::aura(KROVIKAN_PLAGUE,"Krovikan Plague","{2}{B}",ObjectFilter::creature().not_subtype("Wall").you_control())
.with_ability(Ability::triggered(Trigger::this_enters(), vec![], draw_next_upkeep()).with_text("When this Aura enters, draw a card at the beginning of the next turn's upkeep."))
.with_ability(tap_enchanted(vec![TargetSpec::any_target()], Effect::seq(vec![Effect::damage(1, 0), put_counters(Objects::Attached, CounterKind::power_toughness(0, -1), 1)])).with_text("Tap enchanted creature: This Aura deals 1 damage to any target. Put a -0/-1 counter on enchanted creature. Activate only if enchanted creature is untapped."))
}
