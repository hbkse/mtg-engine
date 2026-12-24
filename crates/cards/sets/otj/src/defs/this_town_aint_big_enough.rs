use crate::helpers::*;
use crate::ids::THIS_TOWN_AINT_BIG_ENOUGH;
use mtg_engine_core::ability::Ability;
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::{Amount, Condition, Effect, Objects};
use mtg_engine_core::target::{ObjectFilter, TargetSpec};

// This Town Ain't Big Enough: This spell costs {3} less to cast if it targets a permanent you control.
// Return up to two target nonland permanents to their owners' hands.
pub fn card() -> CardDefinition {
    let yours = |index: usize| Condition::Matches {
        what: Objects::Target(index),
        filter: ObjectFilter::permanent().you_control(),
    };
    CardDefinition::instant(
        THIS_TOWN_AINT_BIG_ENOUGH,
        "This Town Ain't Big Enough",
        "{4}{U}",
    )
    // Rule 601.2f: determined with the chosen targets; either target counts.
    .with_ability(Ability::CostsLess {
        amount: 3,
        per: None,
        condition: Some(Condition::Any(vec![yours(0), yours(1)])),
    })
    .spell(
        vec![TargetSpec::object(nonland_permanent()).up_to(Amount::Fixed(2))],
        Effect::ReturnToHand(Objects::EachTarget),
    )
}
