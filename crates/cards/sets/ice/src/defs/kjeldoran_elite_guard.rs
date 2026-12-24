use crate::helpers::ice_age::{only_if, when_it_leaves_this_turn};
use crate::ids::KJELDORAN_ELITE_GUARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::TargetSpec;

// Kjeldoran Elite Guard: {T}: Target creature gets +2/+2 until end of turn. When that creature leaves the battlefield this turn, sacrifice this creature. Activate only during combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(KJELDORAN_ELITE_GUARD,"Kjeldoran Elite Guard","{3}{W}",&["Human","Soldier"],2,2)
.with_ability(only_if(Ability::activated(vec![Cost::Tap], vec![TargetSpec::creature()], Effect::seq(vec![Effect::pump(Objects::Target(0), 2, 2), when_it_leaves_this_turn(Objects::Target(0), Effect::sacrifice(Objects::This))])), Condition::DuringCombat { before_blockers: false }).with_text("{T}: Target creature gets +2/+2 until end of turn. When that creature leaves the battlefield this turn, sacrifice this creature. Activate only during combat."))
}
