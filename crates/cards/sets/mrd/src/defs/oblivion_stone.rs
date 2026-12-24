use crate::helpers::*;
use crate::ids::OBLIVION_STONE;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::ability::Cost;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Effect;
use mtg_engine_core::effect::Objects;
use mtg_engine_core::target::ObjectFilter;
use mtg_engine_core::target::TargetSpec;

// Oblivion Stone: {4}, {T}: Put a fate counter on target permanent.
// {5}, {T}, Sacrifice this artifact: Destroy each nonland permanent without a fate counter on it, then remove all fate counters from all permanents.
pub fn card() -> CardDefinition {
    CardDefinition::artifact(OBLIVION_STONE, "Oblivion Stone", "{3}")
.with_ability(Ability::activated(vec![mana("{4}"), Cost::Tap], vec![TargetSpec::permanent()], put_counters(Objects::Target(0), named("fate"), 1)).with_text("{4}, {T}: Put a fate counter on target permanent."))
.with_ability(Ability::activated(vec![mana("{5}"), Cost::Tap, Cost::SacrificeThis], vec![], Effect::seq(vec![
    Effect::Destroy(Objects::Matching(nonland_permanent().except(ObjectFilter::permanent().with_counter(named("fate"))))),
    remove_all_from_each(ObjectFilter::permanent(), "fate"),
])).with_text("{5}, {T}, Sacrifice this artifact: Destroy each nonland permanent without a fate counter on it, then remove all fate counters from all permanents."))
}
