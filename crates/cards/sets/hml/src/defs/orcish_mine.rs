use crate::helpers::*;
use crate::ids::ORCISH_MINE;
use mtg_engine_core::ability::{Ability, StaticAbility, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef};
use mtg_engine_core::target::ObjectFilter;

// Orcish Mine: Enchant land
// This Aura enters with three ore counters on it.
// At the beginning of your upkeep and whenever enchanted land becomes tapped, remove an ore counter from this Aura.
// When the last ore counter is removed from this Aura, destroy enchanted land and this Aura deals 2 damage to that land's controller.
pub fn card() -> CardDefinition {
    CardDefinition::aura(ORCISH_MINE,"Orcish Mine","{1}{R}{R}",ObjectFilter::permanent().with_type(CardType::Land))
.with_ability(Ability::Static(StaticAbility::EntersWithCounters { filter: ObjectFilter::attached_self(), counter: named("ore"), count: Amount::Fixed(3), condition: None }))
.with_ability(Ability::triggered(Trigger::AnyOf(vec![Trigger::your_upkeep(), Trigger::becomes_tapped(ObjectFilter::attached())]), vec![], Effect::RemoveCounters { from: Objects::This, counter: named("ore"), count: Amount::Fixed(1) }).with_text("At the beginning of your upkeep and whenever enchanted land becomes tapped, remove an ore counter from this Aura."))
.with_ability(Ability::triggered(Trigger::counters_removed(ObjectFilter::attached_self(), named("ore"), true), vec![], Effect::seq(vec![Effect::Destroy(Objects::Attached), Effect::damage(2, DamageTo::Players(PlayerRef::ControllerOfAttached))])).with_text("When the last ore counter is removed from this Aura, destroy enchanted land and this Aura deals 2 damage to that land's controller."))
}
