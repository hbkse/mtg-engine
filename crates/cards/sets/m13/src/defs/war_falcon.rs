use crate::helpers::*;
use crate::ids::WAR_FALCON;
use mtg_engine_core::ability::{Ability, Keyword::Flying, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// War Falcon: Flying
// This creature can't attack unless you control a Knight or a Soldier.
pub fn card() -> CardDefinition {
    CardDefinition::creature(WAR_FALCON, "War Falcon", "{W}", &["Bird"], 2, 1)
        .with_keywords(&[Flying])
        // Rule 508.1c: "can't attack unless ..." is a restriction while the
        // condition doesn't hold.
        .with_ability(Ability::as_long_as(
            Condition::Not(Box::new(you_control_one(
                ObjectFilter::permanent()
                    .subtype("Knight")
                    .subtype("Soldier"),
            ))),
            StaticAbility::Restriction {
                filter: ObjectFilter::attached_self(),
                restriction: Restriction::CantAttack,
            },
        ))
}
