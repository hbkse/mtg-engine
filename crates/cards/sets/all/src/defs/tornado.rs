use crate::helpers::*;
use crate::ids::TORNADO;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Effect, Objects, Quantity};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Tornado: Cumulative upkeep {G} (At the beginning of your upkeep, put an age counter on this permanent, then sacrifice it unless you pay its upkeep cost for each age counter on it.)
// {2}{G}, Pay 3 life for each velocity counter on this enchantment: Destroy target permanent and put a velocity counter on this enchantment. Activate only once each turn.
pub fn card() -> CardDefinition {
    CardDefinition::enchantment(TORNADO,"Tornado","{4}{G}")
.with_ability(Ability::cumulative_upkeep("{G}"))
.with_ability(Ability::activated_once_per_turn(vec![mana("{2}{G}"), Cost::PayLifeAmount(Amount::Scaled(Box::new(Amount::Quantity { of: Objects::This, what: Quantity::Counters(named("velocity")) }), 3))], vec![TargetSpec::object(ObjectFilter::permanent())], Effect::seq(vec![Effect::Destroy(Objects::Target(0)), put_counters(Objects::This, named("velocity"), 1)])).with_text("{2}{G}, Pay 3 life for each velocity counter on this enchantment: Destroy target permanent and put a velocity counter on this enchantment. Activate only once each turn."))
}
