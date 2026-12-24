use crate::helpers::*;
use crate::ids::MINDLESS_NULL;
use mtg_engine_core::ability::{Ability, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Mindless Null: This creature can't block unless you control a Vampire.
pub fn card() -> CardDefinition {
    CardDefinition::creature(MINDLESS_NULL, "Mindless Null", "{2}{B}", &["Zombie"], 2, 2)
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent().subtype("Vampire"),
            ))),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantBlock,
            },
        ))
}
