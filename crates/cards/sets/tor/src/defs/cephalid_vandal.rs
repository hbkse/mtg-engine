use crate::helpers::*;
use crate::ids::CEPHALID_VANDAL;
use mtg_engine_core::ability::{Ability, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, PlayerRef, Quantity};

// Cephalid Vandal: At the beginning of your upkeep, put a shred counter on this creature. Then mill a card for each shred counter on this creature.
pub fn card() -> CardDefinition {
    let shred = || named("shred");
    CardDefinition::creature(CEPHALID_VANDAL, "Cephalid Vandal", "{1}{U}", &["Octopus", "Rogue"], 1, 1)
    .with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], Effect::seq(vec![
  put_counters(Objects::This, shred(), 1),
  Effect::Mill { player: PlayerRef::Controller, count: Amount::Quantity { of: Objects::This, what: Quantity::Counters(shred()) } },
  ])).with_text("At the beginning of your upkeep, put a shred counter on this creature. Then mill a card for each shred counter on this creature."))
}
