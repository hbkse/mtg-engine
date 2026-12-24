use crate::helpers::*;
use crate::ids::PENDRELL_FLUX;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects, PlayerRef, ResolutionCost};
use mtg_engine_core::target::ObjectFilter;

// Pendrell Flux: Enchant creature
// Enchanted creature has "At the beginning of your upkeep, sacrifice this creature unless you pay its mana cost."
pub fn card() -> CardDefinition {
    CardDefinition::aura(PENDRELL_FLUX, "Pendrell Flux", "{1}{U}", ObjectFilter::creature())
.with_ability(Ability::Static(StaticAbility::GrantAbility { filter: ObjectFilter::attached(), ability: Box::new(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::PayOrElse { payer: PlayerRef::Controller, cost: ResolutionCost::ManaCostOf { of: Objects::This, reduced_by: 0 }, then: None, otherwise: Some(Box::new(Effect::sacrifice(Objects::This))) }).with_text("At the beginning of your upkeep, sacrifice this creature unless you pay its mana cost.")) }))
}
