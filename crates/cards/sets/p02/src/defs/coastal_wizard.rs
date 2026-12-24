use crate::helpers::*;
use crate::ids::COASTAL_WIZARD;
use mtg_engine_core::ability::{Ability, Cost};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{FilterZone, ObjectFilter, Predicate, TargetSpec};

// Coastal Wizard: {T}: Return this creature and another target creature to their owners' hands. Activate only during your turn, before attackers are declared.
pub fn card() -> CardDefinition {
    CardDefinition::creature(COASTAL_WIZARD, "Coastal Wizard", "{2}{U}{U}", &["Human", "Wizard"], 1, 1).with_ability(before_attackers_on_your_turn(Ability::activated(vec![Cost::Tap], vec![TargetSpec::object(ObjectFilter::creature().other())], 
// Rule 608.2c: both at once.
Effect::ReturnToHand(Objects::Matching(ObjectFilter::in_zone(FilterZone::Any).any_of(vec![ObjectFilter::permanent().this(), ObjectFilter::permanent().with(Predicate::IsTarget(0))]))))).with_text("{T}: Return this creature and another target creature to their owners' hands. Activate only during your turn, before attackers are declared."))
}
