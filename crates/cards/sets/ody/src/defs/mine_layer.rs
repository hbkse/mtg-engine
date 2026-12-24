use crate::helpers::*;
use crate::ids::MINE_LAYER;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType};
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::ObjectFilter;

// Mine Layer: {1}{R}, {T}: Put a mine counter on target land.
// Whenever a land with a mine counter on it becomes tapped, destroy it.
// When this creature leaves the battlefield, remove all mine counters from all lands.
pub fn card() -> CardDefinition {
    let mine = || named("mine");
    let mined = || {
        ObjectFilter::permanent()
            .with_type(CardType::Land)
            .with_counter(mine())
    };
    CardDefinition::creature(MINE_LAYER, "Mine Layer", "{3}{R}", &["Dwarf"], 1, 1)
    .with_ability(Ability::activated(vec![mana("{1}{R}"), Cost::Tap], vec![target_land()], put_counters(Objects::Target(0), mine(), 1)).with_text("{1}{R}, {T}: Put a mine counter on target land."))
    .with_ability(Ability::triggered(Trigger::becomes_tapped(mined()), vec![], Effect::Destroy(Objects::Triggering)).with_text("Whenever a land with a mine counter on it becomes tapped, destroy it."))
    .with_ability(Ability::triggered(Trigger::this_leaves(), vec![], Effect::ForEachObject { what: Objects::Matching(mined()), effect: Box::new(Effect::RemoveCounters { from: Objects::Affected, counter: mine(), count: Amount::Quantity { of: Objects::Affected, what: Quantity::Counters(mine()) } }) }).with_text("When this creature leaves the battlefield, remove all mine counters from all lands."))
}
