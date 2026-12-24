use crate::helpers::*;
use crate::ids::CHAOS_LORD;
use mtg_engine_core::ability::{Ability, Keyword, StaticAbility, Trigger};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Condition, Effect, Objects, PlayerRef};
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Chaos Lord: First strike
// At the beginning of your upkeep, target opponent gains control of this creature if the number of permanents is even.
// This creature can attack as though it had haste unless it entered this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(CHAOS_LORD,"Chaos Lord","{4}{R}{R}{R}",&["Human"],7,7)
.with_keywords(&[Keyword::FirstStrike])
.with_ability(Ability::triggered(Trigger::your_upkeep(), vec![TargetSpec::opponent()], Effect::when(Condition::Not(Box::new(Condition::AmountIsOdd(count(ObjectFilter::permanent())))), Effect::GainControl { what: Objects::This, player: PlayerRef::Target(0), until_end_of_turn: false })).with_text("At the beginning of your upkeep, target opponent gains control of this creature if the number of permanents is even."))
.with_ability(Ability::Static(StaticAbility::AttackAsThoughHaste { filter: ObjectFilter::attached_self().with(Predicate::Not(Box::new(Predicate::EnteredZoneThisTurn))), defending: None }))
}
