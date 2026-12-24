use crate::helpers::*;
use crate::ids::BOMB_SQUAD;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, DamageTo, Effect, Objects, PlayerRef, Quantity, That};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Bomb Squad: {T}: Put a fuse counter on target creature.
// At the beginning of your upkeep, put a fuse counter on each creature with a fuse counter on it.
// Whenever a creature has four or more fuse counters on it, remove all fuse counters from it and destroy it. That creature deals 4 damage to its controller.
pub fn card() -> CardDefinition {
    let fuse = || named("fuse");
    CardDefinition::creature(BOMB_SQUAD, "Bomb Squad", "{3}{R}", &["Dwarf"], 1, 1)
    .with_ability(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature()], put_counters(Objects::Target(0), fuse(), 1)).with_text("{T}: Put a fuse counter on target creature."))
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], put_counters(Objects::Matching(ObjectFilter::creature().with_counter(fuse())), fuse(), 1)).with_text("At the beginning of your upkeep, put a fuse counter on each creature with a fuse counter on it."))
    // Rule 603.8: a state trigger, for each such creature.
    .with_ability(Ability::triggered(Trigger::StateOfEach(ObjectFilter::creature().with_counters_at_least(fuse(), 4)), vec![], Effect::seq(vec![
  Effect::RemoveCounters { from: Objects::Triggering, counter: fuse(), count: Amount::Quantity { of: Objects::Triggering, what: Quantity::Counters(fuse()) } },
  Effect::Destroy(Objects::Triggering),
  Effect::DealDamage { from: Objects::Triggering, to: DamageTo::Players(PlayerRef::ControllerOf(That::Triggering)), amount: Amount::Fixed(4) },
  ])).with_text("Whenever a creature has four or more fuse counters on it, remove all fuse counters from it and destroy it. That creature deals 4 damage to its controller."))
}
