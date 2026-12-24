use crate::helpers::ice_age::only_if;
use crate::helpers::*;
use crate::ids::TRADE_CARAVAN;
use mtg_engine_core::ability::{Ability, Cost, Trigger};
use mtg_engine_core::card::{CardDefinition, CardType, Supertype};
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Trade Caravan: At the beginning of your upkeep, put a currency counter on this creature.
// Remove two currency counters from this creature: Untap target basic land. Activate only during an opponent's upkeep.
pub fn card() -> CardDefinition {
    CardDefinition::creature(TRADE_CARAVAN,"Trade Caravan","{W}",&["Human","Nomad"],1,1)
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![], put_counters(Objects::This, named("currency"), 1)).with_text("At the beginning of your upkeep, put a currency counter on this creature."))
.with_ability(only_if(Ability::activated(vec![Cost::RemoveCounters { counter: named("currency"), count: 2 }], vec![TargetSpec::object(ObjectFilter::permanent().with_type(CardType::Land).supertype(Supertype::Basic))], Effect::Untap(Objects::Target(0))), Condition::All(vec![Condition::Not(Box::new(Condition::YourTurn)), Condition::DuringStep(Step::Upkeep)])).with_text("Remove two currency counters from this creature: Untap target basic land. Activate only during an opponent's upkeep."))
}
