use crate::helpers::*;
use crate::ids::OLOG_HAI_CRUSHER;
use mtg_engine_core::ability::{Ability, Keyword, Restriction, StaticAbility};
use mtg_engine_core::card::CardDefinition;
use mtg_engine_core::effect::Condition;
use mtg_engine_core::target::ObjectFilter;

// Olog-hai Crusher: Trample
// This creature can't block unless you control a Goblin or Orc.
pub fn card() -> CardDefinition {
    CardDefinition::creature(
        OLOG_HAI_CRUSHER,
        "Olog-hai Crusher",
        "{3}{R}",
        &["Troll", "Soldier"],
        4,
        4,
    )
    .with_keywords(&[Keyword::Trample])
    .with_ability(Ability::as_long_as(
        Condition::Not(Box::new(you_control_one(
            ObjectFilter::permanent().subtype("Goblin").subtype("Orc"),
        ))),
        StaticAbility::Restriction {
            filter: ObjectFilter::attached_self(),
            restriction: Restriction::CantBlock,
        },
    ))
}
