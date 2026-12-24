use crate::helpers::*;
use crate::ids::DAUGHTER_OF_THE_DEEP;
use crate::token_ids;
use mtg_engine_core::ability::{Ability, Cost, Restriction, Trigger, Who};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// Daughter of the Deep: Whenever you draw your second card each turn, create a 1/1 blue Merfolk creature token.
// {U}, {T}: Target Merfolk can't be blocked this turn.
pub fn card() -> CardDefinition {
    CardDefinition::creature(DAUGHTER_OF_THE_DEEP, "Daughter of the Deep", "{1}{U}", &["Merfolk", "Noble"], 2, 1)
.with_ability(Ability::triggered(Trigger::draws(Who::You, Some(2)), vec![], Effect::create_tokens(token("msc", token_ids::MERFOLK_1_1_BLUE), 1)).with_text("Whenever you draw your second card each turn, create a 1/1 blue Merfolk creature token."))
.with_ability(Ability::activated(
    vec![mana("{U}"), Cost::Tap],
    // "Target Merfolk": any permanent of that subtype.
    vec![TargetSpec::object(ObjectFilter::permanent().subtype("Merfolk"))],
    Effect::restrict(Objects::Target(0), Restriction::CantBeBlocked),
).with_text("{U}, {T}: Target Merfolk can't be blocked this turn."))
}
