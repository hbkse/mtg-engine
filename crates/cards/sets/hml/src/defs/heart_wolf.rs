use crate::helpers::ice_age::{only_if, when_it_leaves_this_turn};
use crate::helpers::*;
use crate::ids::HEART_WOLF;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Heart Wolf: First strike
// {T}: Target Dwarf creature gets +2/+0 and gains first strike until end of turn. When that creature leaves the battlefield this turn, sacrifice this creature. Activate only during combat.
pub fn card() -> CardDefinition {
    CardDefinition::creature(HEART_WOLF,"Heart Wolf","{3}{R}",&["Wolf"],2,2)
.with_keywords(&[Keyword::FirstStrike])
.with_ability(only_if(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().subtype("Dwarf"))], Effect::seq(vec![pump_and_grant(Objects::Target(0), 2, 0, Keyword::FirstStrike), when_it_leaves_this_turn(Objects::Target(0), Effect::sacrifice(Objects::This))])), Condition::DuringCombat { before_blockers: false }).with_text("{T}: Target Dwarf creature gets +2/+0 and gains first strike until end of turn. When that creature leaves the battlefield this turn, sacrifice this creature. Activate only during combat."))
}
