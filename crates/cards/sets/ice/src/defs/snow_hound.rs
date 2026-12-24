use crate::helpers::*;
use crate::ids::SNOW_HOUND;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::mana::Color;
use mtg_engine_core::target::{ObjectFilter, Predicate, TargetSpec};

// Snow Hound: {1}, {T}: Return this creature and target green or blue creature you control to their owner's hand.
pub fn card() -> CardDefinition {
    CardDefinition::creature(SNOW_HOUND,"Snow Hound","{2}{W}",&["Dog"],1,1)
.with_ability(
// Rule 608.2c: both at once.
Ability::activated(vec![mana("{1}"), Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().color(Color::Green).color(Color::Blue).you_control())], Effect::ReturnToHand(Objects::Matching(ObjectFilter::permanent().any_of(vec![ObjectFilter::attached_self(), ObjectFilter::permanent().with(Predicate::IsTarget(0))])))).with_text("{1}, {T}: Return this creature and target green or blue creature you control to their owner's hand."))
}
