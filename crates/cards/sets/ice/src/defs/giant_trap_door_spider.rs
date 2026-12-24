use crate::helpers::*;
use crate::ids::GIANT_TRAP_DOOR_SPIDER;
use mtg_engine_core::ability::{Ability, Cost, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ControllerFilter, ObjectFilter, Predicate, TargetSpec};

// Giant Trap Door Spider: {1}{R}{G}, {T}: Exile this creature and target creature without flying that's attacking you.
pub fn card() -> CardDefinition {
    CardDefinition::creature(GIANT_TRAP_DOOR_SPIDER,"Giant Trap Door Spider","{1}{R}{G}",&["Spider"],2,3)
.with_ability(
// Rule 608.2c: both at once.
Ability::activated(vec![mana("{1}{R}{G}"), Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().without_keyword(Keyword::Flying).attacking_player(ControllerFilter::You))], Effect::exile(Objects::Matching(ObjectFilter::permanent().any_of(vec![ObjectFilter::attached_self(), ObjectFilter::permanent().with(Predicate::IsTarget(0))])))).with_text("{1}{R}{G}, {T}: Exile this creature and target creature without flying that's attacking you."))
}
