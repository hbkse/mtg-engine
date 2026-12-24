use crate::helpers::*;
use crate::ids::MOMENTUM;
use mtg_engine_core::ability::{Ability, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::target::ObjectFilter;

// Momentum: Enchant creature
// At the beginning of your upkeep, you may put a growth counter on this Aura.
// Enchanted creature gets +1/+1 for each growth counter on this Aura.
pub fn card() -> CardDefinition {
    CardDefinition::aura(MOMENTUM, "Momentum", "{2}{G}", ObjectFilter::creature())
        .with_ability(may_add_counter_each_upkeep(
            "growth",
            "At the beginning of your upkeep, you may put a growth counter on this Aura.",
        ))
        .with_ability(Ability::Static(StaticAbility::ModifyPowerToughness {
            filter: ObjectFilter::attached(),
            power: counters_on_this(named("growth")),
            toughness: counters_on_this(named("growth")),
        }))
}
