use crate::helpers::ice_age::{doesnt_untap, only_if};
use crate::helpers::*;
use crate::ids::MARJHAN;
use mtg_engine_core::ability::{Ability, Cost, Keyword, Restriction, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};
use mtg_engine_core::turn::Step;

// Marjhan: This creature doesn't untap during your untap step.
// {U}{U}, Sacrifice a creature: Untap this creature. Activate only during your upkeep.
// This creature can't attack unless defending player controls an Island.
// {U}{U}: This creature gets -1/-0 until end of turn and deals 1 damage to target attacking creature without flying.
// When you control no Islands, sacrifice this creature.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MARJHAN,"Marjhan","{5}{U}{U}",&["Serpent"],8,8)
.with_ability(doesnt_untap(ObjectFilter::attached_self()))
.with_ability(only_if(Ability::activated(vec![mana("{U}{U}"), Cost::SacrificeMatching(creatures_you_control())], vec![], Effect::Untap(Objects::This)), Condition::All(vec![Condition::YourTurn, Condition::DuringStep(Step::Upkeep)])).with_text("{U}{U}, Sacrifice a creature: Untap this creature. Activate only during your upkeep."))
.with_ability(Ability::Static(StaticAbility::Restriction { filter: ObjectFilter::attached_self(), restriction: Restriction::cant_attack_unless_defending_player_controls(ObjectFilter::permanent().subtype("Island")) }))
.with_ability(Ability::activated(vec![mana("{U}{U}")], vec![TargetSpec::object(ObjectFilter::creature().attacking().without_keyword(Keyword::Flying))], Effect::seq(vec![Effect::pump_self(-1, 0), Effect::damage(1, 0)])).with_text("{U}{U}: This creature gets -1/-0 until end of turn and deals 1 damage to target attacking creature without flying."))
.with_ability(
// Rule 603.8: a state trigger.
Ability::triggered(Trigger::State(Condition::Not(Box::new(you_control_one(ObjectFilter::permanent().subtype("Island"))))), vec![], Effect::sacrifice(Objects::This)).with_text("When you control no Islands, sacrifice this creature."))
}
