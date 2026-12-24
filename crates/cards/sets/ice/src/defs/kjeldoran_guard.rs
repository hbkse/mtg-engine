use crate::helpers::ice_age::{only_if, snow_land, when_it_leaves_this_turn};
use crate::helpers::*;
use crate::ids::KJELDORAN_GUARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, TargetSpec};

// Kjeldoran Guard: {T}: Target creature gets +1/+1 until end of turn. When that creature leaves the battlefield this turn, sacrifice this creature. Activate only during combat and only if defending player controls no snow lands.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KJELDORAN_GUARD,"Kjeldoran Guard","{1}{W}",&["Human","Soldier"],1,1)
.with_ability(only_if(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature()], Effect::seq(vec![Effect::pump(Objects::Target(0), 1, 1), when_it_leaves_this_turn(Objects::Target(0), Effect::sacrifice(Objects::This))])), Condition::All(vec![Condition::DuringCombat { before_blockers: false }, Condition::Not(Box::new(one_exists(snow_land().controlled_by(ControllerFilter::DefendingPlayer))))])).with_text("{T}: Target creature gets +1/+1 until end of turn. When that creature leaves the battlefield this turn, sacrifice this creature. Activate only during combat and only if defending player controls no snow lands."))
}
