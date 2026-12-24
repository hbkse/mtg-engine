use crate::helpers::*;
use crate::ids::PREHISTORIC_TURTLESAURUS;
use mtg_engine_core::ability::{Ability, Keyword};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::object::CounterKind;

// Prehistoric Turtlesaurus: This spell costs {1} less to cast if you control a creature with a +1/+1 counter on it.
// Vigilance (Attacking doesn't cause this creature to tap.)
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        PREHISTORIC_TURTLESAURUS,
        "Prehistoric Turtlesaurus",
        "{4}{G}",
        &["Mutant", "Ninja", "Turtle", "Dinosaur"],
        4,
        5,
    )
    .with_ability(Ability::CostsLess {
        amount: 1,
        per: None,
        condition: Some(you_control_one(
            creatures_you_control().with_counter(CounterKind::PlusOnePlusOne),
        )),
    })
    .with_keywords(&[Keyword::Vigilance])
}
